//! Helpers tenseur **i32** (T4 dtype int) : aplatir un tenseur
//! fully `Int` fitting i32, and rebuild the tensor
//! de sortie. Palier du shader `spv::shader_i`.

use crate::rt_value::RtValue;

/// Flattens a **fully `Int`** tensor fitting i32 →
/// `Some(Vec<i32>)`; else `None` (the f64/CPU path decides).
pub fn flat_i32(t: &RtValue) -> Option<Vec<i32>> {
    fn go(v: &RtValue, out: &mut Vec<i32>) -> Option<()> {
        match v {
            RtValue::List(l) => {
                for x in l.lock().unwrap().iter() {
                    go(x, out)?;
                }
                Some(())
            }
            RtValue::Int(i) if *i >= i32::MIN as i64 && *i <= i32::MAX as i64 => {
                out.push(*i as i32);
                Some(())
            }
            _ => None,
        }
    }
    let mut out = Vec::new();
    go(t, &mut out)?;
    Some(out)
}

// (The i32 output is reconverted to `f64`+`build_v` on the `tensg` side
// — `type()` parity with the `ew` CPU stage which returns Floats.)
