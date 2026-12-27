//! Builtins collections : sorted, enumerate, zip.

use crate::RtValue;
use std::cmp::Ordering;

/// Names handled by this module (dispatch in `call_builtin`).
pub const LIST_FNS: &[&str] = &["sorted", "enumerate", "zip", "any", "all"];

/// Collection builtin dispatch.
pub fn call_listfn(name: &str, args: &[RtValue]) -> Result<RtValue, String> {
    match name {
        "sorted" => sorted(args),
        "enumerate" => enumerate(args),
        "zip" => zip(args),
        "any" | "all" => truthiness(name, args),
        _ => Err(crate::terr!("unknown listfn '{name}'", "listfn inconnu '{name}'")),
    }
}

/// `any(l)` / `all(l)` — truthiness of at least one / all elements.
fn truthiness(name: &str, args: &[RtValue]) -> Result<RtValue, String> {
    match args {
        [RtValue::List(l)] => {
            let items = l.lock().unwrap();
            let b = if name == "any" {
                items.iter().any(|v| v.truthy())
            } else {
                items.iter().all(|v| v.truthy())
            };
            Ok(RtValue::Bool(b))
        }
        [v] => Err(crate::terr!("{name} expects list, got {}", "{name} attend list, reçu {}", v.type_name())),
        _ => Err(crate::terr!("{name} expects 1 arg", "{name} attend 1 arg")),
    }
}

/// `sorted(list)` — new sorted list (original untouched).
/// Homogeneous sort: mixed int/float OK, str among themselves OK.
fn sorted(args: &[RtValue]) -> Result<RtValue, String> {
    // list → clone ; set/dict/str → via `list()` (clés/caractères).
    let mut v = match args {
        [RtValue::List(l)] => l.lock().unwrap().clone(),
        [RtValue::Set(_) | RtValue::Dict(_) | RtValue::Str(_)] => {
            match crate::corefns::call_core("list", args)? {
                RtValue::List(l) => l.lock().unwrap().clone(),
                _ => unreachable!(),
            }
        }
        [v] => return Err(crate::terr!("sorted expects list, got {}", "sorted attend list, reçu {}", v.type_name())),
        _ => return Err(crate::terr!("sorted expects 1 arg", "sorted attend 1 arg")),
    };
    v.sort_by(|a, b| cmp_vals(a, b).unwrap_or(Ordering::Equal));
    if v.windows(2).any(|w| cmp_vals(&w[0], &w[1]).is_none()) {
        return Err(crate::terr!("sorted: unsortable heterogeneous elements", "sorted : éléments hétérogènes non triables"));
    }
    Ok(RtValue::list(v))
}

/// Cross-type comparison: numerics among themselves, str among themselves.
pub(crate) fn cmp_vals(a: &RtValue, b: &RtValue) -> Option<Ordering> {
    use RtValue as V;
    match (a, b) {
        (V::Int(x), V::Int(y)) => Some(x.cmp(y)),
        (V::Float(x), V::Float(y)) => x.partial_cmp(y),
        (V::Int(x), V::Float(y)) => (*x as f64).partial_cmp(y),
        (V::Float(x), V::Int(y)) => x.partial_cmp(&(*y as f64)),
        (V::Str(x), V::Str(y)) => Some(x.cmp(y)),
        _ => None,
    }
}

/// `enumerate(l)` → `[[0, a], [1, b], ...]` ; `enumerate(l, start)`.
fn enumerate(args: &[RtValue]) -> Result<RtValue, String> {
    let (l, start) = match args {
        [RtValue::List(l)] => (l.clone(), 0i64),
        [RtValue::List(l), RtValue::Int(s)] => (l.clone(), *s),
        [v, ..] => return Err(crate::terr!("enumerate expects list, got {}", "enumerate attend list, reçu {}", v.type_name())),
        _ => return Err(crate::terr!("enumerate expects (list, start?)", "enumerate attend (list, start?)")),
    };
    let items = l.lock().unwrap().clone();
    Ok(RtValue::list(
        items
            .iter()
            .enumerate()
            .map(|(i, v)| {
                RtValue::list(vec![RtValue::Int(start + i as i64), v.clone()])
            })
            .collect(),
    ))
}

/// `zip(a, b)` → `[[a0, b0], [a1, b1], ...]` — shortest length.
fn zip(args: &[RtValue]) -> Result<RtValue, String> {
    match args {
        [RtValue::List(a), RtValue::List(b)] => {
            let av = a.lock().unwrap();
            let bv = b.lock().unwrap();
            Ok(RtValue::list(
                av.iter()
                    .zip(bv.iter())
                    .map(|(x, y)| RtValue::list(vec![x.clone(), y.clone()]))
                    .collect(),
            ))
        }
        _ => Err(crate::terr!("zip expects (list, list)", "zip attend (list, list)")),
    }
}
