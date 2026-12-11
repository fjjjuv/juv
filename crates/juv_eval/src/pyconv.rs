//! `Json` → Juv `Value` conversion for the Python bridge (M7) —
//! the declared `-> ty` decides the shape (`int`/`float`/`bool`/`str`/
//! `none`/`list`), `any` lets the data dictate.

use crate::error::EvalError;
use crate::json_parse::Json;
use crate::value::Value;

/// `Json` → `Value` by the function's declared `-> ty`.
pub fn to_value(j: Json, ret: &str, name: &str, line: u32) -> Result<Value, EvalError> {
    let err = |w: &str| {
        EvalError::new(juv_rt::terr!("{name}: Python returned {w}, expected {ret}", "{name} : retour Python {w}, attendu {ret}"), line)
    };
    Ok(match ret {
        "int" => match j {
            Json::Num(n) if n.fract() == 0.0 => Value::Int(n as i64),
            Json::Bool(b) => Value::Int(b as i64),
            _ => return Err(err(&juv_rt::terr!("non-integer", "non-entier"))),
        },
        "float" => match j {
            Json::Num(n) => Value::Float(n),
            Json::Bool(b) => Value::Float(b as u8 as f64),
            _ => return Err(err(&juv_rt::terr!("non-numeric", "non-numérique"))),
        },
        "bool" => match j {
            Json::Bool(b) => Value::Bool(b),
            _ => return Err(err(&juv_rt::terr!("non-boolean", "non-booléen"))),
        },
        "str" => match j {
            Json::Str(s) => Value::Str(s),
            _ => return Err(err(&juv_rt::terr!("non-string", "non-chaîne"))),
        },
        "none" => Value::None,
        "list" => match j {
            Json::Arr(xs) => Value::list(xs.into_iter().map(auto).collect()),
            _ => return Err(err(&juv_rt::terr!("non-list", "non-liste"))),
        },
        // `any`: shape dictated by the data itself
        _ => auto(j),
    })
}

/// Auto conversion: finite integral Num → Int else Float; Obj → Dict
/// (str keys); recursive for containers.
fn auto(j: Json) -> Value {
    match j {
        Json::Null => Value::None,
        Json::Bool(b) => Value::Bool(b),
        Json::Num(n) if n.fract() == 0.0 && n.is_finite() => Value::Int(n as i64),
        Json::Num(n) => Value::Float(n),
        Json::Str(s) => Value::Str(s),
        Json::Arr(xs) => Value::list(xs.into_iter().map(auto).collect()),
        Json::Obj(m) => Value::dict(
            m.into_iter()
                .map(|(k, v)| (juv_rt::RtKey::Str(k), auto(v)))
                .collect(),
        ),
    }
}
