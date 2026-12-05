//! Builtins dict : keys, values, has, get, del, items.

use crate::{RtKey, RtValue};

/// Noms gérés par ce module (dispatch dans `call_builtin`).
pub const DICT_FNS: &[&str] = &["keys", "values", "has", "get", "del", "items"];

/// Dispatch des builtins dict.
pub fn call_dictfn(name: &str, args: &[RtValue]) -> Result<RtValue, String> {
    match name {
        "keys" => keys(args),
        "values" => values(args),
        "has" => has(args),
        "get" => get(args),
        "del" => del(args),
        "items" => items(args),
        _ => Err(format!("dictfn inconnu '{name}'")),
    }
}

fn dict_of(args: &[RtValue]) -> Result<crate::rt_value::JuvDict, String> {
    match args.first() {
        Some(RtValue::Dict(d)) => Ok(d.clone()),
        Some(v) => Err(format!("attendu dict, reçu {}", v.type_name())),
        None => Err("dict attendu".into()),
    }
}

/// `keys(d)` → liste des clés (triées — BTreeMap déterministe).
fn keys(args: &[RtValue]) -> Result<RtValue, String> {
    let d = dict_of(args)?;
    let out: Vec<RtValue> =
        d.lock().unwrap().keys().map(|k| k.to_value()).collect();
    Ok(RtValue::list(out))
}

/// `values(d)` → liste des valeurs (ordre des clés triées).
fn values(args: &[RtValue]) -> Result<RtValue, String> {
    let d = dict_of(args)?;
    let out: Vec<RtValue> = d.lock().unwrap().values().cloned().collect();
    Ok(RtValue::list(out))
}

/// `items(d)` → `[[clé, valeur], ...]` — pour `for k, v in items(d)`.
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
    let k = RtKey::of(args.get(1).ok_or("has attend (dict, clé)")?)?;
    let found = d.lock().unwrap().contains_key(&k);
    Ok(RtValue::Bool(found))
}

/// `get(d, k)` → valeur ou none ; `get(d, k, défaut)` → ou défaut.
fn get(args: &[RtValue]) -> Result<RtValue, String> {
    let d = dict_of(args)?;
    let k = RtKey::of(args.get(1).ok_or("get attend (dict, clé, défaut?)")?)?;
    let default = args.get(2).cloned().unwrap_or(RtValue::None);
    let got = d.lock().unwrap().get(&k).cloned();
    Ok(got.unwrap_or(default))
}

/// `del(d, k)` — supprime la clé (silencieux si absente).
fn del(args: &[RtValue]) -> Result<RtValue, String> {
    // `del(xs, i)` supprime l'index d'une liste ; `del(d, k)` la clé.
    if let Some(RtValue::List(l)) = args.first() {
        let i = match args.get(1) {
            Some(RtValue::Int(i)) => *i,
            _ => return Err("del attend (list, index int)".into()),
        };
        let mut v = l.lock().unwrap();
        let n = v.len() as i64;
        let j = if i < 0 { i + n } else { i };
        if j < 0 || j >= n {
            return Err(format!("del: index {i} hors limites"));
        }
        v.remove(j as usize);
        return Ok(RtValue::None);
    }
    let d = dict_of(args)?;
    let k = RtKey::of(args.get(1).ok_or("del attend (dict, clé)")?)?;
    d.lock().unwrap().remove(&k);
    Ok(RtValue::None)
}
