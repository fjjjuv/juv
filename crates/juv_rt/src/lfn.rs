//! Builtins front Lua : `lget(t, k)` / `lset(t, k, v)` — la
//! table Lua indexe à partir de **1** ; `List`/`Str` → `k−1`,
//! `Dict` → clé `k` directe. Lecture hors bornes → `none`
//! (règle Lua `t[i]` absent → nil).

use crate::rt_value::RtKey;
use crate::RtValue;

pub fn call(name: &str, args: &[RtValue]) -> Result<RtValue, String> {
    match name {
        "lget" => lget(args),
        "lset" => lset(args),
        _ => Err(format!("builtin lua inconnu : {name}")),
    }
}

/// `lget(t, k)` → `t[k]` : liste/str → index `k−1` ; dict → `k`.
fn lget(a: &[RtValue]) -> Result<RtValue, String> {
    let [t, k] = a else {
        return Err("lget attend 2 args".into());
    };
    match t {
        RtValue::List(l) => {
            let i = idx(k)? - 1;
            Ok(if i < 0 {
                RtValue::None
            } else {
                l.lock().unwrap().get(i as usize)
                    .cloned().unwrap_or(RtValue::None)
            })
        }
        RtValue::Str(s) => {
            let i = idx(k)? - 1;
            Ok(if i < 0 {
                RtValue::None
            } else {
                s.chars().nth(i as usize)
                    .map(|c| RtValue::Str(c.to_string()))
                    .unwrap_or(RtValue::None)
            })
        }
        RtValue::Dict(d) => Ok(d.lock().unwrap()
            .get(&RtKey::of(k)?).cloned().unwrap_or(RtValue::None)),
        _ => Err(format!("indexation impossible sur {t:?}")),
    }
}

/// `lset(t, k, v)` → `t[k] = v` : liste → `k−1` (trous → `none`),
/// dict → clé `k`. Rend `v` (pas utilisé).
fn lset(a: &[RtValue]) -> Result<RtValue, String> {
    let [t, k, v] = a else {
        return Err("lset attend 3 args".into());
    };
    match t {
        RtValue::List(l) => {
            let i = idx(k)? - 1;
            if i < 0 {
                return Err("index de table négatif".into());
            }
            let mut l = l.lock().unwrap();
            while l.len() <= i as usize {
                l.push(RtValue::None);
            }
            l[i as usize] = v.clone();
        }
        RtValue::Dict(d) => {
            d.lock().unwrap().insert(RtKey::of(k)?, v.clone());
        }
        _ => return Err(format!("indexation impossible sur {t:?}")),
    }
    Ok(v.clone())
}

/// `k` → i64 (les tables Lua indexent des entiers).
fn idx(k: &RtValue) -> Result<i64, String> {
    match k {
        RtValue::Int(i) => Ok(*i),
        RtValue::Float(f) => Ok(*f as i64),
        _ => Err("index de table non numérique".into()),
    }
}
