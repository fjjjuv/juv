//! Builtins collections : sorted, enumerate, zip.

use crate::RtValue;
use std::cmp::Ordering;

/// Noms gérés par ce module (dispatch dans `call_builtin`).
pub const LIST_FNS: &[&str] = &["sorted", "enumerate", "zip", "any", "all"];

/// Dispatch des builtins collections.
pub fn call_listfn(name: &str, args: &[RtValue]) -> Result<RtValue, String> {
    match name {
        "sorted" => sorted(args),
        "enumerate" => enumerate(args),
        "zip" => zip(args),
        "any" | "all" => truthiness(name, args),
        _ => Err(format!("listfn inconnu '{name}'")),
    }
}

/// `any(l)` / `all(l)` — vérité d'au moins un / tous les éléments.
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
        [v] => Err(format!("{name} attend list, reçu {}", v.type_name())),
        _ => Err(format!("{name} attend 1 arg")),
    }
}

/// `sorted(list)` — nouvelle liste triée (l'originale intacte).
/// Tri homogène : int/float mélangés OK, str entre elles OK.
fn sorted(args: &[RtValue]) -> Result<RtValue, String> {
    match args {
        [RtValue::List(l)] => {
            let mut v = l.lock().unwrap().clone();
            v.sort_by(|a, b| cmp_vals(a, b).unwrap_or(Ordering::Equal));
            if v.windows(2).any(|w| cmp_vals(&w[0], &w[1]).is_none()) {
                return Err("sorted : éléments hétérogènes non triables".into());
            }
            Ok(RtValue::list(v))
        }
        [v] => Err(format!("sorted attend list, reçu {}", v.type_name())),
        _ => Err("sorted attend 1 arg".into()),
    }
}

/// Comparaison inter-types : numériques entre eux, str entre elles.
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
        [v, ..] => return Err(format!("enumerate attend list, reçu {}", v.type_name())),
        _ => return Err("enumerate attend (list, start?)".into()),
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

/// `zip(a, b)` → `[[a0, b0], [a1, b1], ...]` — longueur du plus court.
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
        _ => Err("zip attend (list, list)".into()),
    }
}
