//! Palier CPU **f32 opt-in** (T4c — `n_add32`/`n_mul32`/`n_sum32`)
//! — `f64 → f32 → f64` rounding for exact parity with the
//! f32 shaders (same bits, same `type()`).

use crate::rt_value::RtValue;
use crate::tensaux as tx;

/// `ew` in **f32 precision** (opt-in `n_add32`/`n_mul32`) — the
/// CPU stage rounds each cell `f64 → f32 → f32 result → f64`
/// : exact parity with the f32 shader (same bits, same `type()`).
pub fn ew32(a: &RtValue, b: &RtValue, mul: bool) -> Result<RtValue, String> {
    crate::tensops::ew(a, b, mul).and_then(|v| round32(&v))
}

fn round32(v: &RtValue) -> Result<RtValue, String> {
    match v {
        RtValue::List(l) => {
            let g = l.lock().unwrap();
            let v: Result<Vec<_>, _> = g.iter().map(round32).collect();
            Ok(tx::list_of(v?))
        }
        RtValue::Float(f) => Ok(RtValue::Float((*f as f32) as f64)),
        other => Ok(other.clone()),
    }
}

/// `Σ t` en accumulation **f32** séquentielle (opt-in `n_sum32`)
/// — documented CPU semantics; the f32 GPU reduction belongs
/// to the same rounding-error class (different order).
pub fn sum32(a: &RtValue) -> Result<RtValue, String> {
    fn go(v: &RtValue, acc: &mut f32) -> Result<(), String> {
        match v {
            RtValue::List(l) => {
                for x in l.lock().unwrap().iter() {
                    go(x, acc)?;
                }
                Ok(())
            }
            RtValue::Int(i) => {
                *acc += *i as f32;
                Ok(())
            }
            RtValue::Float(f) => {
                *acc += *f as f32;
                Ok(())
            }
            _ => Err(crate::terr!("n_sum32: non-numeric cell", "n_sum32 : case non numérique")),
        }
    }
    let mut acc = 0f32;
    go(a, &mut acc)?;
    Ok(RtValue::Float(acc as f64))
}

