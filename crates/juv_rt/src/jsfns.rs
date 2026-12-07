//! Builtins de pont JS (`juv ingest f.js`) : `jstype` (noms
//! `typeof` JS) et `jnum` (`Number(x)` — jamais d'erreur,
//! invalide → nan).

use crate::RtValue;

/// `jstype(v)` → "number"/"string"/"boolean"/"object"/
/// "function"/"undefined" — les noms JS, pas les noms Juv.
pub fn jstype(args: &[RtValue]) -> Result<RtValue, String> {
    match args {
        [v] => Ok(RtValue::Str(match v {
            RtValue::Int(_) | RtValue::Float(_) => "number",
            RtValue::Str(_) => "string",
            RtValue::Bool(_) => "boolean",
            RtValue::Func(_) | RtValue::Builtin(_) | RtValue::Closure(_) => "function",
            RtValue::None => "undefined",
            _ => "object",
        }.into())),
        _ => Err("jstype attend 1 arg".into()),
    }
}

/// `jnum(v)` — `Number(x)` JS : str→float, ""→0, bool→1/0,
/// invalide/none → nan.
pub fn jnum(args: &[RtValue]) -> Result<RtValue, String> {
    match args {
        [v] => Ok(RtValue::Float(match v {
            RtValue::Float(x) => *x,
            RtValue::Int(x) => *x as f64,
            RtValue::Bool(b) => if *b { 1.0 } else { 0.0 },
            RtValue::Str(s) => {
                let t = s.trim();
                if t.is_empty() { 0.0 } else { t.parse().unwrap_or(f64::NAN) }
            }
            _ => f64::NAN,
        })),
        _ => Err("jnum attend 1 arg".into()),
    }
}

/// `jint(v)` — float intégral → int (JS n'a qu'un type `number` :
/// `Math.floor(4.7)` affiche `4`, pas `4.0`).
pub fn jint(args: &[RtValue]) -> Result<RtValue, String> {
    match args {
        [RtValue::Int(i)] => Ok(RtValue::Int(*i)),
        [RtValue::Float(f)] => Ok(if f.fract() == 0.0 && f.is_finite() && f.abs() < 9e15 {
            RtValue::Int(*f as i64)
        } else {
            RtValue::Float(*f)
        }),
        [v] => Ok(v.clone()),
        _ => Err("jint attend 1 arg".into()),
    }
}
