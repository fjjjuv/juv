//! Builtins collections, suite : pop avec index/clé, clear.

use crate::rt_value::{JuvList, RtKey};
use crate::{JuvDict, RtValue};

/// `pop_at(l, i)` — retire et renvoie l'élément d'index i
/// (négatifs OK, hors bornes = erreur — `list.pop(i)` Python).
pub fn pop_at(l: &JuvList, i: i64) -> Result<RtValue, String> {
    let mut items = l.lock().unwrap();
    let n = items.len() as i64;
    let j = if i < 0 { i + n } else { i };
    if j < 0 || j >= n {
        return Err(crate::terr!("pop index out of range", "pop: indice hors limites"));
    }
    Ok(items.remove(j as usize))
}

/// `pop_key(d, k, def)` — retire la clé et renvoie la valeur ;
/// `def` si absente, erreur sinon (`dict.pop(k[, def])` Python).
pub fn pop_key(
    d: &JuvDict,
    k: &RtValue,
    def: Option<RtValue>,
) -> Result<RtValue, String> {
    let key = RtKey::of(k)?;
    match d.lock().unwrap().remove(&key) {
        Some(v) => Ok(v),
        None => def.ok_or_else(|| {
            crate::terr!("pop: key not found", "pop: clé absente")
        }),
    }
}

/// `copy(c)` — copie superficielle list/dict/set ; scalaires →
/// identité (`copy.copy` Python).
pub fn copy(args: &[RtValue]) -> Result<RtValue, String> {
    Ok(match args {
        [RtValue::List(l)] => RtValue::list(l.lock().unwrap().clone()),
        [RtValue::Dict(d)] => RtValue::dict(d.lock().unwrap().clone()),
        [RtValue::Set(s)] => RtValue::set(s.lock().unwrap().clone()),
        [v] => v.clone(),
        _ => {
            return Err(crate::terr!(
                "copy expects 1 arg, got {}",
                "copy attend 1 arg, reçu {}",
                args.len()
            ))
        }
    })
}

/// `clear(c)` — vide la liste/dict/set en place (renvoie none).
pub fn clear(args: &[RtValue]) -> Result<RtValue, String> {
    match args {
        [RtValue::List(l)] => l.lock().unwrap().clear(),
        [RtValue::Dict(d)] => d.lock().unwrap().clear(),
        [RtValue::Set(s)] => s.lock().unwrap().clear(),
        [v] => {
            return Err(crate::terr!(
                "clear on {}, not list/dict/set",
                "clear sur {}, pas list/dict/set",
                v.type_name()
            ))
        }
        _ => {
            return Err(crate::terr!(
                "clear expects 1 arg, got {}",
                "clear attend 1 arg, reçu {}",
                args.len()
            ))
        }
    }
    Ok(RtValue::None)
}
