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
        0x23 => m.globs[r.u32()? as usize].1,
        op => return Err(format!("wasm : init_expr op 0x{op:02x}")),
    };
    if r.u8()? != 0x0b {
        return Err("wasm : init_expr sans `end`".into());
    }
    Ok(v)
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
            1 | 3 => return Err("wasm : import table/global non supporté".into()),
            _ => return Err("wasm : kind d'import inconnu".into()),
        }
    }
    Ok(())
}

pub fn data(r: &mut R, m: &mut Mod) -> Result<(), String> {
    for _ in 0..r.u32()? {
        match r.u32()? {
            0 => {
                let V::I32(off) = init_expr(r, m)? else {
                    return Err("wasm : data offset non-i32".into());
                };
                let n = r.u32()? as usize;
                m.data.push((off as u32, r.bytes(n)?.to_vec()));
            }
            // 1 = passif (ignoré v0), 2 = actif avec index mémoire.
            m_ => {
                if m_ == 2 {
                    r.u32()?;
                    init_expr(r, m)?;
                }
                let n = r.u32()? as usize;
                r.bytes(n)?;
            }
        }
    }
    Ok(())
}
