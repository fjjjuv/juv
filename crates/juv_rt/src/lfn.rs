//! Lua front builtins: `lget(t, k)` / `lset(t, k, v)` — the
//! Lua table indexes from **1**; `List`/`Str` → `k−1`,
//! `Dict` → direct key `k`. Out-of-bounds read → `none`
//! (Lua rule `t[i]` absent → nil).

use crate::rt_value::RtKey;
use crate::RtValue;

pub fn call(name: &str, args: &[RtValue]) -> Result<RtValue, String> {
    match name {
        "lget" => lget(args),
        "lset" => lset(args),
        _ => Err(crate::terr!("unknown lua builtin: {name}", "builtin lua inconnu : {name}")),
    }
}

/// `lget(t, k)` → `t[k]`: list/str → index `k−1`; dict → `k`.
fn lget(a: &[RtValue]) -> Result<RtValue, String> {
    let [t, k] = a else {
        return Err(crate::terr!("lget expects 2 args", "lget attend 2 args"));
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
        _ => Err(crate::terr!("cannot index {t:?}", "indexation impossible sur {t:?}")),
    }
}

/// `lset(t, k, v)` → `t[k] = v`: list → `k−1` (holes → `none`),
/// dict → key `k`. Returns `v` (unused).
fn lset(a: &[RtValue]) -> Result<RtValue, String> {
    let [t, k, v] = a else {
        return Err(crate::terr!("lset expects 3 args", "lset attend 3 args"));
    };
    match t {
        RtValue::List(l) => {
            let i = idx(k)? - 1;
            if i < 0 {
                return Err(crate::terr!("negative table index", "index de table négatif"));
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
        _ => return Err(crate::terr!("cannot index {t:?}", "indexation impossible sur {t:?}")),
    }
    Ok(v.clone())
}

/// `k` → i64 (Lua tables index integers).
fn idx(k: &RtValue) -> Result<i64, String> {
    match k {
        RtValue::Int(i) => Ok(*i),
        RtValue::Float(f) => Ok(*f as i64),
        _ => Err(crate::terr!("non-numeric table index", "index de table non numérique")),
    }
}
