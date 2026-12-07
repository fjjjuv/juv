//! Sections secondaires (T2) — globals/data + `init_expr`
//! (`const` et `global.get` seuls, terminé par `end`) + imports
//! (fonctions enregistrées → dispatch hôte dans `host.rs`).

use super::bin::{Mod, V};
use super::rd::R;

/// `expr` constante terminée par `end` : consts + global.get.
pub fn init_expr(r: &mut R, m: &Mod) -> Result<V, String> {
    let v = match r.u8()? {
        0x41 => V::I32(r.i32()?),
        0x42 => V::I64(r.i64()?),
        0x43 => V::F32(r.f32()?),
        0x44 => V::F64(r.f64()?),
        // `global.get` : espace index = importées ++ locales —
        // les importées n'ont pas de valeur au parse (inst).
        0x23 => {
            let i = r.u32()? as usize;
            if i < m.gimps.len() {
                return Err("wasm : init_expr sur global importé".into());
            }
            m.globs.get(i - m.gimps.len())
                .ok_or("wasm : init_expr global hors limites")?.1
        }
        op => return Err(format!("wasm : init_expr op 0x{op:02x}")),
    };
    if r.u8()? != 0x0b {
        return Err("wasm : init_expr sans `end`".into());
    }
    Ok(v)
}

/// Limites `flags min [max]` — fl>1 (shared…) laisse max lu.
fn lim(r: &mut R) -> Result<(u32, Option<u32>), String> {
    let fl = r.u8()?;
    Ok((r.u32()?, if fl == 1 { Some(r.u32()?) } else { None }))
}

/// Offset `i32` d'un segment actif (elem/data).
fn off_expr(r: &mut R, m: &Mod) -> Result<u32, String> {
    let V::I32(o) = init_expr(r, m)? else {
        return Err("wasm : offset non-i32".into());
    };
    Ok(o as u32)
}

/// Table 0 funcref seule (0x70 + limites) — MVP.
pub fn tables(r: &mut R, m: &mut Mod) -> Result<(), String> {
    for _ in 0..r.u32()? {
        if r.u8()? != 0x70 {
            return Err("wasm : table non-funcref".into());
        }
        (m.tab_min, m.tab_max) = lim(r)?;
    }
    Ok(())
}

/// Elems : flag 0 actif table 0 (offset expr), 1 passif,
/// 2 actif table explicite, 3 déclaré — formes `kind 0` fidx
/// seules (les formes à expressions sont refusées v0).
pub fn elems(r: &mut R, m: &mut Mod) -> Result<(), String> {
    for _ in 0..r.u32()? {
        let off = match r.u32()? {
            0 => Some(off_expr(r, m)?),
            1 | 3 => {
                r.u8()?;
                None
            }
            2 => {
                if r.u32()? != 0 {
                    return Err("wasm : elem table ≠ 0".into());
                }
                let o = off_expr(r, m)?;
                r.u8()?;
                Some(o)
            }
            f => return Err(format!("wasm : elem flag {f} (exprs)")),
        };
        let n = r.u32()? as usize;
        let mut fs = Vec::with_capacity(n);
        for _ in 0..n {
            fs.push(r.u32()?);
        }
        m.segs.push((off, fs));
    }
    Ok(())
}

pub fn globals(r: &mut R, m: &mut Mod) -> Result<(), String> {
    for _ in 0..r.u32()? {
        let t = r.u8()?;
        r.u8()?;
        m.globs.push((t, init_expr(r, m)?));
    }
    Ok(())
}

/// Imports : `mod.nom` kind — fonctions enregistrées ; tables et
/// mémoire importées comblent les déclarées (limites de l'import
/// si pas de section locale — patron Emscripten `env.`).
pub fn imports(r: &mut R, m: &mut Mod) -> Result<(), String> {
    for _ in 0..r.u32()? {
        let (md, nm, k) = (r.name()?, r.name()?, r.u8()?);
        match k {
            0 => m.fimps.push((md, nm, r.u32()?)),
            1 => {
                if r.u8()? != 0x70 {
                    return Err("wasm : table non-funcref".into());
                }
                let (mn, mx) = lim(r)?;
                if m.tab_min == 0 {
                    (m.tab_min, m.tab_max) = (mn, mx);
                }
            }
            2 => {
                let (mn, mx) = lim(r)?;
                if m.mem_min == 0 {
                    (m.mem_min, m.mem_max) = (mn, mx);
                }
            }
            3 => {
                let (t, mu) = (r.u8()?, r.u8()?);
                m.gimps.push((md, nm, t, mu == 1));
            }
            _ => return Err("wasm : kind d'import inconnu".into()),
        }
    }
    Ok(())
}

/// Data : flag 0 actif mémoire 0 (offset expr), 1 passif,
/// 2 actif mémoire explicite (index ≠ 0 refusé — une mémoire).
pub fn data(r: &mut R, m: &mut Mod) -> Result<(), String> {
    for _ in 0..r.u32()? {
        let off = match r.u32()? {
            0 => Some(off_expr(r, m)?),
            1 => None,
            2 => {
                if r.u32()? != 0 {
                    return Err("wasm : data mémoire ≠ 0".into());
                }
                Some(off_expr(r, m)?)
            }
            f => return Err(format!("wasm : data flag {f}")),
        };
        let n = r.u32()? as usize;
        m.dsegs.push((off, r.bytes(n)?.to_vec()));
    }
    Ok(())
}
