//! Sections secondaires (T2) — `init_expr` (`const` et
//! `global.get` seuls, terminé par `end`), globals, tags
//! (exceptions), data.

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

/// Offset `i32` d'un segment actif (elem/data).
pub fn off_expr(r: &mut R, m: &Mod) -> Result<u32, String> {
    let V::I32(o) = init_expr(r, m)? else {
        return Err("wasm : offset non-i32".into());
    };
    Ok(o as u32)
}

/// Globales déclarées : `(octet type, valeur init)`.
pub fn globals(r: &mut R, m: &mut Mod) -> Result<(), String> {
    for _ in 0..r.u32()? {
        let t = r.u8()?;
        r.u8()?;
        m.globs.push((t, init_expr(r, m)?));
    }
    Ok(())
}

/// Tags d'exceptions (section 13) : attr 0 + typeidx.
pub fn tags(r: &mut R, m: &mut Mod) -> Result<(), String> {
    for _ in 0..r.u32()? {
        if r.u8()? != 0 {
            return Err("wasm : tag attr".into());
        }
        m.tags.push(r.u32()?);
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
