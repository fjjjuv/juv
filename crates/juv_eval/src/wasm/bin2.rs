//! Sections secondaires (T2) — tables/elems/imports.
//! `lim` = limites `flags min [max]` partagées table/mémoire.

use super::bin::Mod;
use super::rd::R;
use super::bin3::off_expr;

/// Limites `flags min [max]` — fl>1 (shared…) laisse max lu.
pub fn lim(r: &mut R) -> Result<(u32, Option<u32>), String> {
    let fl = r.u8()?;
    Ok((r.u32()?, if fl == 1 { Some(r.u32()?) } else { None }))
}

/// Table 0 funcref seule (0x70 + limites) — MVP.
pub fn tables(r: &mut R, m: &mut Mod) -> Result<(), String> {
    for _ in 0..r.u32()? {
        if r.u8()? != 0x70 {
            return Err(juv_rt::terr!("wasm: non-funcref table", "wasm : table non-funcref"));
        }
        (m.tab_min, m.tab_max) = lim(r)?;
    }
    Ok(())
}

/// Elems: flag 0 active table 0 (offset expr), 1 passive,
/// 2 active explicit table, 3 declared — only `kind 0` fidx
/// forms (expr forms refused in v0).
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

/// Imports : `mod.nom` kind — fonctions enregistrées ; tables et
/// imported memories fill declared ones (import limits if no
/// local section — Emscripten `env.` pattern).
pub fn imports(r: &mut R, m: &mut Mod) -> Result<(), String> {
    for _ in 0..r.u32()? {
        let (md, nm, k) = (r.name()?, r.name()?, r.u8()?);
        match k {
            0 => m.fimps.push((md, nm, r.u32()?)),
            1 => {
                if r.u8()? != 0x70 {
                    return Err(juv_rt::terr!("wasm: non-funcref table", "wasm : table non-funcref"));
                }
                let (mn, mx) = lim(r)?;
                if m.tab_min == 0 {
                    (m.tab_min, m.tab_max) = (mn, mx);
                }
            }
            2 => m.mems.push(lim(r)?),
            3 => {
                let (t, mu) = (r.u8()?, r.u8()?);
                m.gimps.push((md, nm, t, mu == 1));
            }
            _ => return Err(juv_rt::terr!("wasm: unknown import kind", "wasm : kind d'import inconnu")),
        }
    }
    Ok(())
}
