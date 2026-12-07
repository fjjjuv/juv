//! Itérateurs JS (`function*` → `jgen(g())`, `it.next()` →
//! `jnext`, `for…of` → `jvalues`) : un itérateur = dict
//! `{_it: […], _i: 0}` — `_i` muté à chaque `next` (sémantique
//! `{value, done}` JS ; `done` reste `true` ensuite).

use crate::rt_value::RtKey;
use crate::RtValue;
use std::collections::BTreeMap;

pub fn call_it(name: &str, args: &[RtValue]) -> Result<RtValue, String> {
    match name {
        "jgen" => jgen(args),
        "jnext" => jnext(args),
        "jvalues" => jvalues(args),
        "jsym" => jsym(args),
        "jsym_for" => jsym_for(args),
        "jsym_key" => jsym_key(args),
        _ => Err(format!("builtin js inconnu : {name}")),
    }
}

fn dget(d: &RtValue, k: &str) -> Option<RtValue> {
    let RtValue::Dict(d) = d else { return None };
    d.lock().unwrap().get(&RtKey::Str(k.into())).cloned()
}

fn mk(pairs: Vec<(&str, RtValue)>) -> RtValue {
    RtValue::dict(
        pairs
            .into_iter()
            .map(|(k, v)| (RtKey::Str(k.into()), v))
            .collect::<BTreeMap<_, _>>(),
    )
}

/// `jgen(v)` → itérateur `{_it, _i}` ; dict itérateur → passthrough.
fn jgen(a: &[RtValue]) -> Result<RtValue, String> {
    let Some(v) = a.first() else { return Err("jgen attend 1 arg".into()) };
    if dget(v, "_it").is_some() {
        return Ok(v.clone());
    }
    let it = match v {
        RtValue::List(_) => v.clone(),
        RtValue::Str(s) => RtValue::List(std::sync::Arc::new(
            std::sync::Mutex::new(
                s.chars().map(|c| RtValue::Str(c.to_string())).collect(),
            ),
        )),
        _ => RtValue::List(std::sync::Arc::new(std::sync::Mutex::new(
            vec![v.clone()],
        ))),
    };
    Ok(mk(vec![("_it", it), ("_i", RtValue::Int(0))]))
}

/// `jnext(it)` → `{value, done}` — avance `_i` (sticky `done`).
fn jnext(a: &[RtValue]) -> Result<RtValue, String> {
    let Some(v) = a.first() else { return Err("jnext attend 1 arg".into()) };
    let (l, i) = match (dget(v, "_it"), dget(v, "_i")) {
        (Some(RtValue::List(l)), Some(RtValue::Int(i))) => (l, i),
        _ => return Err("jnext : itérateur {_it,_i} attendu".into()),
    };
    let (l2, i2) = (l.lock().unwrap(), i as usize);
    let done = i2 >= l2.len();
    let val = if done { RtValue::None } else { l2[i2].clone() };
    if !done {
        if let RtValue::Dict(d) = v {
            d.lock().unwrap()
                .insert(RtKey::Str("_i".into()), RtValue::Int(i + 1));
        }
    }
    Ok(mk(vec![("value", val), ("done", RtValue::Bool(done))]))
}

/// `jvalues(x)` → `_it` si itérateur-dict, `x` sinon (for…of).
fn jvalues(a: &[RtValue]) -> Result<RtValue, String> {
    let Some(v) = a.first() else { return Err("jvalues attend 1 arg".into()) };
    match dget(v, "_it") {
        Some(l) => Ok(l),
        None => Ok(v.clone()),
    }
}

use std::sync::atomic::{AtomicUsize, Ordering};
static NSYM: AtomicUsize = AtomicUsize::new(0);

/// `jsym(desc)` → symbole unique `_symN:desc` (jamais égal à un autre).
fn jsym(a: &[RtValue]) -> Result<RtValue, String> {
    let d = match a.first() {
        Some(RtValue::Str(s)) => s.as_str(),
        _ => "",
    };
    let n = NSYM.fetch_add(1, Ordering::Relaxed);
    Ok(RtValue::Str(format!("_sym{n}:{d}")))
}

/// `jsym_for(k)` → registre : même symbole `_symf:k` pour la même clé.
fn jsym_for(a: &[RtValue]) -> Result<RtValue, String> {
    let Some(RtValue::Str(k)) = a.first() else {
        return Err("Symbol.for attend une clé".into());
    };
    Ok(RtValue::Str(format!("_symf:{k}")))
}

/// `jsym_key(s)` → clé du registre si `s` vient de `Symbol.for`.
fn jsym_key(a: &[RtValue]) -> Result<RtValue, String> {
    match a.first() {
        Some(RtValue::Str(s)) => Ok(s
            .strip_prefix("_symf:")
            .map(|k| RtValue::Str(k.to_string()))
            .unwrap_or(RtValue::None)),
        _ => Ok(RtValue::None),
    }
}
