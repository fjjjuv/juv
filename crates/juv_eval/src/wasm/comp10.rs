//! ABI canonique — `lift` : valeurs core brutes → `Json`
//! (direct scalar; utf8 `string` → `(ptr,len)` read in the
//! mémoire `opts.memory` — via retptr quand flat > 1).

use super::bin::V;
use super::comp::*;
use super::run::Inst;
use crate::json_parse::Json;

/// `rs` (0 ou 1 valtype) + `out` core bruts → `Json`.
/// flat(rs)>1 (string) → `out=[i32 retptr]` → `(ptr,len)` en
/// mémoire ; scalaire → `out[0]` direct.
pub fn lift(
    st: &mut Inst,
    rs: Option<CT>,
    out: &[V],
    o: &CanonOpts,
) -> Result<Json, String> {
    let Some(ct) = rs else {
        return Ok(Json::Null);
    };
    if matches!(ct, CT::Str) {
        // flat=2 > MAX_FLAT_RESULTS(1) → retptr i32 → lit (ptr,len).
        let Some(&V::I32(rp)) = out.first() else {
            return Err(juv_rt::terr!("canon: i32 retptr expected", "canon : retptr i32 attendu"));
        };
        let mi = o.mem.ok_or(juv_rt::terr!("canon: string without (memory)", "canon : string sans (memory)"))? as usize;
        let mem = st.mems.get(mi).ok_or(juv_rt::terr!("canon: missing memory", "canon : mémoire absente"))?;
        let (a, b) = read_i32s(mem, rp as usize, 2)?;
        return Ok(Json::Str(read_str(mem, a, b)?));
    }
    if matches!(ct, CT::Ty(_)) {
        return Err(juv_rt::terr!("canon: composite result out of v0", "canon : résultat composite hors v0"));
    }
    Ok(match out.first() {
        Some(&V::I32(i)) => match ct {
            CT::Bool => Json::Num((i != 0) as i64 as f64),
            CT::Char => Json::Str(
                char::from_u32(i as u32).unwrap_or('\0').to_string(),
            ),
            CT::S(8) => Json::Num(i as i8 as f64),
            CT::S(16) => Json::Num(i as i16 as f64),
            _ => Json::Num(i as f64),
        },
        Some(&V::I64(i)) => Json::Num(i as f64),
        Some(&V::F32(x)) => Json::Num(x as f64),
        Some(&V::F64(x)) => Json::Num(x),
        None => Json::Null,
    })
}

/// `n` consecutive i32 at `off` in `mem`.
fn read_i32s(mem: &[u8], off: usize, n: usize) -> Result<(i32, i32), String> {
    if off + n * 4 > mem.len() {
        return Err(juv_rt::terr!("canon: retptr out of memory", "canon : retptr hors mémoire"));
    }
    let g = |k: usize| {
        i32::from_le_bytes(mem[off + k * 4..off + k * 4 + 4].try_into().unwrap())
    };
    Ok((g(0), g(1)))
}

/// utf8 string at `(ptr,len)` — bounds checked.
fn read_str(mem: &[u8], ptr: i32, len: i32) -> Result<String, String> {
    let (p, l) = (ptr as usize, len as usize);
    if p + l > mem.len() {
        return Err(juv_rt::terr!("canon: string out of memory", "canon : string hors mémoire"));
    }
    Ok(String::from_utf8_lossy(&mem[p..p + l]).into_owned())
}
