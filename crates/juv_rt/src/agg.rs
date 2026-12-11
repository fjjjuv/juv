//! Builtins d'agrégation et de texte : sum, min, max, reverse,
//! join, upper, lower.

use crate::RtValue;

/// `agg` = names handled by this module.
pub const AGG_BUILTINS: &[&str] =
    &["sum", "min", "max", "reverse", "join", "upper", "lower"];

/// Aggregation/text builtin dispatch.
pub fn call_agg(name: &str, args: &[RtValue]) -> Result<RtValue, String> {
    match name {
        "sum" => fold(args, |acc, v| acc + v, 0.0, |f| f, true),
        "min" => fold(args, f64::min, f64::INFINITY, |f| f, false),
        "max" => fold(args, f64::max, f64::NEG_INFINITY, |f| f, false),
        "reverse" => reverse(args),
        "join" => join(args),
        "upper" => map_str(args, |s| s.to_uppercase()),
        "lower" => map_str(args, |s| s.to_lowercase()),
        _ => Err(crate::terr!("unknown agg '{name}'", "agg inconnu '{name}'")),
    }
}

/// sum/min/max: list or int/float varargs → int if all int.
/// `allow_empty`: sum([]) = 0 (Python); min/max always error.
fn fold(
    args: &[RtValue],
    f: impl Fn(f64, f64) -> f64,
    init: f64,
    out: impl Fn(f64) -> f64,
    allow_empty: bool,
) -> Result<RtValue, String> {
    let items = extract(args)?;
    if items.is_empty() {
        if !allow_empty {
            return Err(crate::terr!("aggregate on empty collection", "agrégat sur collection vide"));
        }
        return Ok(RtValue::Int(0));
    }
    let mut all_int = true;
    let mut acc = init;
    for v in &items {
        match v {
            RtValue::Int(i) => acc = f(acc, *i as f64),
            RtValue::Float(x) => {
                all_int = false;
                acc = f(acc, *x);
            }
            other => return Err(crate::terr!("{} not numeric", "{} non numérique", other.type_name())),
        }
    }
    let r = out(acc);
    if all_int {
        Ok(RtValue::Int(r as i64))
    } else {
        Ok(RtValue::Float(r))
    }
}

/// Liste en argument unique, ou varargs.
fn extract(args: &[RtValue]) -> Result<Vec<RtValue>, String> {
    match args {
        [RtValue::List(l)] => Ok(l.lock().unwrap().clone()),
        _ => Ok(args.to_vec()),
    }
}

fn reverse(args: &[RtValue]) -> Result<RtValue, String> {
    match args {
        [RtValue::List(l)] => {
            let mut v = l.lock().unwrap().clone();
            v.reverse();
            Ok(RtValue::list(v))
        }
        [RtValue::Str(s)] => Ok(RtValue::Str(s.chars().rev().collect())),
        [v] => Err(crate::terr!("reverse({}) invalid", "reverse({}) invalide", v.type_name())),
        _ => Err(crate::terr!("reverse expects 1 arg", "reverse attend 1 arg")),
    }
}

fn join(args: &[RtValue]) -> Result<RtValue, String> {
    match args {
        [RtValue::List(l), RtValue::Str(sep)] => {
            let parts: Vec<String> =
                l.lock().unwrap().iter().map(|v| format!("{v}")).collect();
            Ok(RtValue::Str(parts.join(sep)))
        }
        [RtValue::List(l)] => {
            let parts: Vec<String> =
                l.lock().unwrap().iter().map(|v| format!("{v}")).collect();
            Ok(RtValue::Str(parts.join("")))
        }
        _ => Err(crate::terr!("join expects (list, sep?)", "join attend (list, sep?)")),
    }
}

fn map_str(args: &[RtValue], f: impl Fn(&str) -> String) -> Result<RtValue, String> {
    match args {
        [RtValue::Str(s)] => Ok(RtValue::Str(f(s))),
        [v] => Err(crate::terr!("expected str, got {}", "attendu str, reçu {}", v.type_name())),
        _ => Err(crate::terr!("expected 1 arg", "attendu 1 arg")),
    }
}
