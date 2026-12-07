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

/// Table 0 funcref seule (0x70 + limites) — MVP.
pub fn tables(r: &mut R, m: &mut Mod) -> Result<(), String> {
    for _ in 0..r.u32()? {
        if r.u8()? != 0x70 {
            return Err("wasm : table non-funcref".into());
        }
        let fl = r.u8()?;
        m.tab_min = r.u32()?;
        m.tab_max = if fl == 1 { Some(r.u32()?) } else { None };
    }
    Ok(())
}

/// Elems : flag 0 actif table 0 (offset expr), 1 passif,
/// 2 actif table explicite, 3 déclaré — formes `kind 0` fidx
/// seules (les formes à expressions sont refusées v0).
pub fn elems(r: &mut R, m: &mut Mod) -> Result<(), String> {
    for _ in 0..r.u32()? {
        let off = match r.u32()? {
            0 => {
                let V::I32(o) = init_expr(r, m)? else {
                    return Err("wasm : elem offset non-i32".into());
                };
                Some(o as u32)
            }
            1 | 3 => {
                r.u8()?;
                None
            }
            2 => {
                if r.u32()? != 0 {
                    return Err("wasm : elem table ≠ 0".into());
                }
                let V::I32(o) = init_expr(r, m)? else {
                    return Err("wasm : elem offset non-i32".into());
                };
                r.u8()?;
                Some(o as u32)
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
        let _mut = r.u8()?;
        let v = init_expr(r, m)?;
        m.globs.push((t, v));
    }
    Ok(())
}

/// Imports : `mod.nom` kind — fonctions enregistrées, mémoire
/// traitée comme la déclarée (limites de l'import si pas de
/// section mem), tables/globales refusées v0.
pub fn imports(r: &mut R, m: &mut Mod) -> Result<(), String> {
    for _ in 0..r.u32()? {
        let (md, nm, k) = (r.name()?, r.name()?, r.u8()?);
        match k {
            0 => m.fimps.push((md, nm, r.u32()?)),
            2 => {
                let fl = r.u8()?;
                let mn = r.u32()?;
                if m.mem_min == 0 {
                    m.mem_min = mn;
                    m.mem_max = if fl == 1 { Some(r.u32()?) } else { None };
                } else if fl == 1 {
                    r.u32()?;
                }
            }
            3 => {
                let (t, mu) = (r.u8()?, r.u8()?);
                m.gimps.push((md, nm, t, mu == 1));
            }
            1 => return Err("wasm : import table non supporté".into()),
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
            0 => {
                let V::I32(o) = init_expr(r, m)? else {
                    return Err("wasm : data offset non-i32".into());
                };
                Some(o as u32)
            }
            1 => None,
            2 => {
                if r.u32()? != 0 {
                    return Err("wasm : data mémoire ≠ 0".into());
                }
                let V::I32(o) = init_expr(r, m)? else {
                    return Err("wasm : data offset non-i32".into());
                };
                Some(o as u32)
            }
            f => return Err(format!("wasm : data flag {f}")),
        };
        let n = r.u32()? as usize;
        m.dsegs.push((off, r.bytes(n)?.to_vec()));
    }
    Ok(())
}
