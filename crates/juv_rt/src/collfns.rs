//! Builtins collections mutables : insert/remove/extend/sort/update,
//! `dmerge` (fresh merged dict — `{...o}` spread of the front-ends).

use crate::{rt_value::RtKey, RtValue};
use std::cmp::Ordering;
use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};

pub const COLL_FNS: &[&str] =
    &["insert", "remove", "extend", "sort", "setdefault", "update", "dmerge", "clear", "copy"];

pub fn call_coll(name: &str, args: &[RtValue]) -> Result<RtValue, String> {
    match name {
        // `insert(l, i, v)` — in-place insertion (negatives OK)
        "insert" => match args {
            [RtValue::List(l), RtValue::Int(i), v] => {
                let mut items = l.lock().unwrap();
                let n = items.len() as i64;
                let j = if *i < 0 { (i + n).max(0) } else { (*i).min(n) };
                items.insert(j as usize, v.clone());
                Ok(RtValue::None)
            }
            [a, b, c] => Err(crate::terr!(
                "insert(list, int, v) expected, got ({}, {}, {})", "insert(list, int, v) attendu, reçu ({}, {}, {})",
                a.type_name(),
                b.type_name(),
                c.type_name()
            )),
            _ => Err(crate::terr!("insert expects 3 args, got {}", "insert attend 3 args, reçu {}", args.len())),
        },
        // `remove(l, v)` — 1re occurrence ; `remove(d, k)` — clé ;
        // `remove(s, v)` — error if absent (vs discard)
        "remove" => match args {
            [RtValue::List(l), v] => {
                let mut items = l.lock().unwrap();
                match items.iter().position(|x| x == v) {
                    Some(i) => {
                        items.remove(i);
                        Ok(RtValue::None)
                    }
                    None => Err(crate::terr!("remove: element not found", "remove: élément absent")),
                }
            }
            [RtValue::Dict(d), k] => {
                let key = crate::RtKey::of(k)?;
                d.lock().unwrap().remove(&key);
                Ok(RtValue::None)
            }
            [RtValue::Set(s), v] => {
                let key = crate::RtKey::of(v)?;
                if !s.lock().unwrap().remove(&key) {
                    return Err(crate::terr!("remove: element not found", "remove: élément absent"));
                }
                Ok(RtValue::None)
            }
            [v, _] => {
                Err(crate::terr!("remove on {}, not list/dict", "remove sur {}, pas list/dict", v.type_name()))
            }
            _ => Err(crate::terr!("remove expects 2 args, got {}", "remove attend 2 args, reçu {}", args.len())),
        },
        // `extend(l, l2)` — in-place concatenation
        "extend" => match args {
            [RtValue::List(a), RtValue::List(b)] => {
                let src = b.lock().unwrap().clone();
                a.lock().unwrap().extend(src);
                Ok(RtValue::None)
            }
            [RtValue::List(_), other] => Err(crate::terr!(
                "extend expects a list, not {}", "extend attend une liste, pas {}",
                other.type_name()
            )),
            [v, _] => Err(crate::terr!("extend on {}, not list", "extend sur {}, pas list", v.type_name())),
            _ => Err(crate::terr!("extend expects 2 args, got {}", "extend attend 2 args, reçu {}", args.len())),
        },
        // `sort(l)` — in-place sort (returns none)
        "sort" => match args {
            [RtValue::List(l)] => {
                let mut items = l.lock().unwrap();
                items.sort_by(|a, b| {
                    crate::listfns::cmp_vals(a, b).unwrap_or(Ordering::Equal)
                });
                Ok(RtValue::None)
            }
            [v] => Err(crate::terr!("sort expects list, not {}", "sort attend list, pas {}", v.type_name())),
            _ => Err(crate::terr!("sort expects 1 arg, got {}", "sort attend 1 arg, reçu {}", args.len())),
        },
        // `clear(c)` — vide list/dict/set en place
        "clear" => crate::collfns2::clear(args),
        // `copy(c)` — copie superficielle
        "copy" => crate::collfns2::copy(args),
        // `setdefault(d, k, v)` — reads k or inserts v and returns it
        "setdefault" => match args {
            [RtValue::Dict(d), k, v] => {
                let key = crate::RtKey::of(k)?;
                let mut m = d.lock().unwrap();
                Ok(m.entry(key).or_insert_with(|| v.clone()).clone())
            }
            [v, _, _] => {
                Err(crate::terr!("setdefault on {}, not dict", "setdefault sur {}, pas dict", v.type_name()))
            }
            _ => {
                Err(crate::terr!("setdefault expects 3 args, got {}", "setdefault attend 3 args, reçu {}", args.len()))
            }
        },
        // `update(d, d2)` — merges d2 into d (in place)
        "update" => match args {
            [RtValue::Dict(a), RtValue::Dict(b)] => {
                let src = b.lock().unwrap().clone();
                a.lock().unwrap().extend(src);
                Ok(RtValue::None)
            }
            [v, _] => Err(crate::terr!("update on {}, not dict", "update sur {}, pas dict", v.type_name())),
            _ => Err(crate::terr!("update expects 2 args, got {}", "update attend 2 args, reçu {}", args.len())),
        },
        // `dmerge(d1, d2, …)` → **new** dict merged left→right
        // (spread `{...a, ...b}` — `update` mute, lui).
        "dmerge" => {
            let mut out: BTreeMap<RtKey, RtValue> = BTreeMap::new();
            for d in args {
                let RtValue::Dict(d) = d else {
                    return Err(crate::terr!("dmerge on {}, not dict", "dmerge sur {}, pas dict", d.type_name()))
                };
                out.extend(d.lock().unwrap().clone());
            }
            Ok(RtValue::Dict(Arc::new(Mutex::new(out))))
        }
        _ => Err(crate::terr!("unknown coll: {name}", "coll inconnu: {name}")),
    }
}
