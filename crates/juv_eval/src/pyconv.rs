//! Conversion `Json` → `Value` Juv pour le pont Python (M7) —
//! le `-> ty` déclaré décide la forme (`int`/`float`/`bool`/`str`/
//! `none`/`list`), `any` se laisse dicter par la donnée.

use crate::error::EvalError;
use crate::json_parse::Json;
use crate::value::Value;

/// `Json` → `Value` selon le `-> ty` déclaré de la fonction.
pub fn to_value(j: Json, ret: &str, name: &str, line: u32) -> Result<Value, EvalError> {
    let err = |w: &str| {
        EvalError::new(format!("{name} : retour Python {w}, attendu {ret}"), line)
    };
    Ok(match ret {
        "int" => match j {
            Json::Num(n) if n.fract() == 0.0 => Value::Int(n as i64),
            Json::Bool(b) => Value::Int(b as i64),
            _ => return Err(err("non-entier")),
        },
        "float" => match j {
            Json::Num(n) => Value::Float(n),
            Json::Bool(b) => Value::Float(b as u8 as f64),
            _ => return Err(err("non-numérique")),
        },
        "bool" => match j {
            Json::Bool(b) => Value::Bool(b),
            _ => return Err(err("non-booléen")),
        },
        "str" => match j {
            Json::Str(s) => Value::Str(s),
            _ => return Err(err("non-chaîne")),
        },
        "none" => Value::None,
        "list" => match j {
            Json::Arr(xs) => Value::list(xs.into_iter().map(auto).collect()),
            _ => return Err(err("non-liste")),
        },
        // `any` : forme dictée par la donnée elle-même
        _ => auto(j),
    })
}

/// Conversion auto : Num entier fini → Int sinon Float ; Obj → Dict
/// (clés str) ; récursif pour les conteneurs.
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
