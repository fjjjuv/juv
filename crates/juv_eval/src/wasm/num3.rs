//! Troncatures saturantes (T2) — `0xfc 0..7` : NaN→0,
//! saturation aux bornes du type cible (signé/unsigné, 32/64).

use super::bin::V;

/// `i32|i64.trunc_sat_f32|f64_s|u` — sub-opcode `s`: bit2 = 64
/// bits, bit0 = non-signé ; NaN→0, ±∞/débordement → borne.
pub fn sat(s: u32, vs: &mut Vec<V>) -> Result<(), String> {
    let f = match vs.pop() {
        Some(V::F32(x)) => x as f64,
        Some(V::F64(x)) => x,
        _ => return Err(juv_rt::terr!("wasm: float trunc_sat expected", "wasm : trunc_sat flottant attendu")),
    };
    let (w64, lo, hi): (bool, i128, i128) = match s {
        0 | 2 => (false, i32::MIN.into(), i32::MAX.into()),
        1 | 3 => (false, 0, u32::MAX.into()),
        4 | 6 => (true, i64::MIN.into(), i64::MAX.into()),
        5 | 7 => (true, 0, u64::MAX.into()),
        _ => return Err(format!("wasm : trunc_sat {s}")),
    };
    let v = if f.is_nan() {
        0
    } else if f <= lo as f64 {
        lo
    } else if f >= hi as f64 {
        hi
    } else {
        f.trunc() as i128
    };
    vs.push(if w64 { V::I64(v as i64) } else { V::I32(v as i32) });
    Ok(())
}
