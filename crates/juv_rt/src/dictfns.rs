//! Builtins dict : keys, values, has, get, del, items.

use crate::{RtKey, RtValue};

/// Names handled by this module (dispatch in `call_builtin`).
pub const DICT_FNS: &[&str] = &["keys", "values", "has", "get", "del", "items"];

/// Dict builtin dispatch.
pub fn call_dictfn(name: &str, args: &[RtValue]) -> Result<RtValue, String> {
    match name {
        "keys" => keys(args),
        "values" => values(args),
        "has" => has(args),
        "get" => get(args),
        "del" => del(args),
        "items" => items(args),
        _ => Err(crate::terr!("unknown dictfn '{name}'", "dictfn inconnu '{name}'")),
    }
}

fn dict_of(args: &[RtValue]) -> Result<crate::rt_value::JuvDict, String> {
    match args.first() {
        Some(RtValue::Dict(d)) => Ok(d.clone()),
        Some(v) => Err(crate::terr!("expected dict, got {}", "attendu dict, reçu {}", v.type_name())),
        None => Err(crate::terr!("dict expected", "dict attendu")),
    }
}

/// `keys(d)` → list of keys (sorted — deterministic BTreeMap).
fn keys(args: &[RtValue]) -> Result<RtValue, String> {
    let d = dict_of(args)?;
    let out: Vec<RtValue> =
        d.lock().unwrap().keys().map(|k| k.to_value()).collect();
    Ok(RtValue::list(out))
}

/// `values(d)` → list of values (sorted-key order).
fn values(args: &[RtValue]) -> Result<RtValue, String> {
    let d = dict_of(args)?;
    let out: Vec<RtValue> = d.lock().unwrap().values().cloned().collect();
    Ok(RtValue::list(out))
}

/// `items(d)` → `[[key, value], ...]` — for `for k, v in items(d)`.
fn items(args: &[RtValue]) -> Result<RtValue, String> {
    let d = dict_of(args)?;
    let out: Vec<RtValue> = d
        .lock()
        .unwrap()
        .iter()
        .map(|(k, v)| RtValue::list(vec![k.to_value(), v.clone()]))
        .collect();
    Ok(RtValue::list(out))
}

/// `has(d, k)` → bool (équivalent de `k in d`).
fn has(args: &[RtValue]) -> Result<RtValue, String> {
    let d = dict_of(args)?;
    let k = RtKey::of(args.get(1).ok_or(crate::terr!("has expects (dict, key)", "has attend (dict, clé)"))?)?;
    let found = d.lock().unwrap().contains_key(&k);
    Ok(RtValue::Bool(found))
}

/// `get(d, k)` → value or none; `get(d, k, default)` → or default.
fn get(args: &[RtValue]) -> Result<RtValue, String> {
    let d = dict_of(args)?;
    let k = RtKey::of(args.get(1).ok_or(crate::terr!("get expects (dict, key, default?)", "get attend (dict, clé, défaut?)"))?)?;
    let default = args.get(2).cloned().unwrap_or(RtValue::None);
    let got = d.lock().unwrap().get(&k).cloned();
    Ok(got.unwrap_or(default))
}

/// `del(d, k)` — deletes the key (silent if absent).
fn del(args: &[RtValue]) -> Result<RtValue, String> {
    // `del(xs, i)` removes a list index; `del(d, k)` the key.
    if let Some(RtValue::List(l)) = args.first() {
        let i = match args.get(1) {
            Some(RtValue::Int(i)) => *i,
            _ => return Err(crate::terr!("del expects (list, int index)", "del attend (list, index int)")),
        };
        let mut v = l.lock().unwrap();
        let n = v.len() as i64;
        let j = if i < 0 { i + n } else { i };
        if j < 0 || j >= n {
            return Err(crate::terr!("del: index {i} out of bounds", "del: index {i} hors limites"));
        }
        v.remove(j as usize);
        return Ok(RtValue::None);
    }
    let d = dict_of(args)?;
    let k = RtKey::of(args.get(1).ok_or(crate::terr!("del expects (dict, key)", "del attend (dict, clé)"))?)?;
    d.lock().unwrap().remove(&k);
    Ok(RtValue::None)
}
