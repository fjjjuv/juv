//! Helpers tenseur **i32** (T4 dtype int) : aplatir un tenseur
//! entièrement `Int` tenant en i32, et reconstruire le tenseur
//! de sortie. Palier du shader `spv::shader_i`.

use crate::rt_value::RtValue;

/// Aplatit un tenseur **entièrement `Int`** et tenant en i32 →
/// `Some(Vec<i32>)` ; sinon `None` (le chemin f64/CPU décide).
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

// (La sortie i32 est reconvertie en `f64`+`build_v` côté `tensg`
// — parité `type()` avec le palier CPU `ew` qui rend des Floats.)
