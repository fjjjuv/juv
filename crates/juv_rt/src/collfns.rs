//! Builtins collections mutables : insert/remove/extend/sort/update,
//! `dmerge` (dict frais fusionné — spread `{...o}` des front-ends).

use crate::{rt_value::RtKey, RtValue};
use std::cmp::Ordering;
use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};

pub const COLL_FNS: &[&str] =
    &["insert", "remove", "extend", "sort", "setdefault", "update", "dmerge"];

pub fn call_coll(name: &str, args: &[RtValue]) -> Result<RtValue, String> {
    match name {
        // `insert(l, i, v)` — insertion en place (négatifs OK)
        "insert" => match args {
            [RtValue::List(l), RtValue::Int(i), v] => {
                let mut items = l.lock().unwrap();
                let n = items.len() as i64;
                let j = if *i < 0 { (i + n).max(0) } else { (*i).min(n) };
                items.insert(j as usize, v.clone());
                Ok(RtValue::None)
            }
            [a, b, c] => Err(format!(
                "insert(list, int, v) attendu, reçu ({}, {}, {})",
                a.type_name(),
                b.type_name(),
                c.type_name()
            )),
            _ => Err(format!("insert attend 3 args, reçu {}", args.len())),
        },
        // `remove(l, v)` — 1re occurrence ; `remove(d, k)` — clé ;
        // `remove(s, v)` — erreur si absent (vs discard)
        "remove" => match args {
            [RtValue::List(l), v] => {
                let mut items = l.lock().unwrap();
                match items.iter().position(|x| x == v) {
                    Some(i) => {
                        items.remove(i);
                        Ok(RtValue::None)
                    }
                    None => Err("remove: élément absent".into()),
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
                    return Err("remove: élément absent".into());
                }
                Ok(RtValue::None)
            }
            [v, _] => {
                Err(format!("remove sur {}, pas list/dict", v.type_name()))
            }
            _ => Err(format!("remove attend 2 args, reçu {}", args.len())),
        },
        // `extend(l, l2)` — concaténation en place
        "extend" => match args {
            [RtValue::List(a), RtValue::List(b)] => {
                let src = b.lock().unwrap().clone();
                a.lock().unwrap().extend(src);
                Ok(RtValue::None)
            }
            [RtValue::List(_), other] => Err(format!(
                "extend attend une liste, pas {}",
                other.type_name()
            )),
            [v, _] => Err(format!("extend sur {}, pas list", v.type_name())),
            _ => Err(format!("extend attend 2 args, reçu {}", args.len())),
        },
        // `sort(l)` — tri en place (retourne none)
        "sort" => match args {
            [RtValue::List(l)] => {
                let mut items = l.lock().unwrap();
                items.sort_by(|a, b| {
                    crate::listfns::cmp_vals(a, b).unwrap_or(Ordering::Equal)
                });
                Ok(RtValue::None)
            }
            [v] => Err(format!("sort attend list, pas {}", v.type_name())),
            _ => Err(format!("sort attend 1 arg, reçu {}", args.len())),
        },
        // `setdefault(d, k, v)` — lit k ou insère v et le retourne
        "setdefault" => match args {
            [RtValue::Dict(d), k, v] => {
                let key = crate::RtKey::of(k)?;
                let mut m = d.lock().unwrap();
                Ok(m.entry(key).or_insert_with(|| v.clone()).clone())
            }
            [v, _, _] => {
                Err(format!("setdefault sur {}, pas dict", v.type_name()))
            }
            _ => {
                Err(format!("setdefault attend 3 args, reçu {}", args.len()))
            }
        },
        // `update(d, d2)` — fusionne d2 dans d (en place)
        "update" => match args {
            [RtValue::Dict(a), RtValue::Dict(b)] => {
                let src = b.lock().unwrap().clone();
                a.lock().unwrap().extend(src);
                Ok(RtValue::None)
            }
            [v, _] => Err(format!("update sur {}, pas dict", v.type_name())),
            _ => Err(format!("update attend 2 args, reçu {}", args.len())),
        },
        // `dmerge(d1, d2, …)` → **nouveau** dict fusionné gauche→droite
        // (spread `{...a, ...b}` — `update` mute, lui).
        "dmerge" => {
            let mut out: BTreeMap<RtKey, RtValue> = BTreeMap::new();
            for d in args {
                let RtValue::Dict(d) = d else {
                    return Err(format!("dmerge sur {}, pas dict", d.type_name()))
                };
                out.extend(d.lock().unwrap().clone());
            }
            Ok(RtValue::Dict(Arc::new(Mutex::new(out))))
        }
        _ => Err(format!("coll inconnu: {name}")),
    }
}
