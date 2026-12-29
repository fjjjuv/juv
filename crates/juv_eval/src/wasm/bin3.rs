//! Sections secondaires (T2) — `init_expr` (`const` et
//! `global.get` only, terminated by `end`), globals, tags
//! (exceptions), data.

use super::bin::{Mod, V};
use super::rd::R;

/// Constant `expr` terminated by `end`: consts + global.get.
pub fn init_expr(r: &mut R, m: &Mod) -> Result<V, String> {
    let v = match r.u8()? {
        0x41 => V::I32(r.i32()?),
        0x42 => V::I64(r.i64()?),
        0x43 => V::F32(r.f32()?),
        0x44 => V::F64(r.f64()?),
        // `global.get` : espace index = importées ++ locales —
        // imported ones have no value at parse (inst).
        0x23 => {
            let i = r.u32()? as usize;
            if i < m.gimps.len() {
                return Err(juv_rt::terr!("wasm: init_expr on imported global", "wasm : init_expr sur global importé"));
            }
            m.globs.get(i - m.gimps.len())
                .ok_or(juv_rt::terr!("wasm: global init_expr out of bounds", "wasm : init_expr global hors limites"))?.1
        }
        op => return Err(format!("wasm : init_expr op 0x{op:02x}")),
    };
    if r.u8()? != 0x0b {
        return Err(juv_rt::terr!("wasm: init_expr without `end`", "wasm : init_expr sans `end`"));
    }
    Ok(v)
}

/// `i32` offset of an active segment (elem/data).
pub fn off_expr(r: &mut R, m: &Mod) -> Result<u32, String> {
    let V::I32(o) = init_expr(r, m)? else {
        return Err(juv_rt::terr!("wasm: non-i32 offset", "wasm : offset non-i32"));
    };
    Ok(o as u32)
}

/// Declared globals: `(type byte, init value)`.
pub fn globals(r: &mut R, m: &mut Mod) -> Result<(), String> {
    for _ in 0..r.u32()? {
        let t = r.u8()?;
        r.u8()?;
        m.globs.push((t, init_expr(r, m)?));
    }
    Ok(())
}

/// N55 : V8/navigateurs exigent la section Tag (13) AVANT Global
/// (6) — juv est plus tolérant → warning plutôt que surprise web.
pub fn tag_order(id: u8, seen_global: &mut bool) {
    if id == 13 && *seen_global {
        eprintln!("{}", juv_rt::terr!(
            "wasm: Tag section after Global — browsers (V8) reject this module; reorder sections",
            "wasm : section Tag après Global — les navigateurs (V8) rejettent ce module ; réordonner les sections"));
    }
    if id == 6 {
        *seen_global = true;
    }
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

/// Data: flag 0 active memory 0, 1 passive (`data.drop`),
/// 2 active explicit memidx (multi-memory).
pub fn data(r: &mut R, m: &mut Mod) -> Result<(), String> {
    for _ in 0..r.u32()? {
        let off = match r.u32()? {
            0 => Some((0, off_expr(r, m)?)),
            1 => None,
            2 => {
                let mi = r.u32()?;
                Some((mi, off_expr(r, m)?))
            }
            f => return Err(format!("wasm : data flag {f}")),
        };
        let n = r.u32()? as usize;
        m.dsegs.push((off, r.bytes(n)?.to_vec()));
    }
    Ok(())
}
