//! Objets distants (M7) — un résultat non sérialisable du worker
//! becomes a *handle* on the Juv side: `{"__fobj":"py"|"js","__foid":id}`.
//! `h.m(a)`, `h[k]` and `h[k]=v` are intercepted before desugaring/
//! dict indexing: the call goes back to the worker, making stateful
//! objects usable (streams, sessions, cursors…) rather than
//! pure functions only.

use crate::error::EvalError;
use crate::json_parse::Json;
use crate::value::Value;

/// Builds the handle's `Json` (becomes a Juv `Dict` via
/// conversion `-> any` de `pyconv`).
pub fn marker(kind: &str, id: i64) -> Json {
    Json::Obj(
        [
            ("__fobj".to_string(), Json::Str(kind.to_string())),
            ("__foid".to_string(), Json::Num(id as f64)),
        ]
        .into_iter()
        .collect(),
    )
}

/// `(kind, id)` if `o` is a foreign dict-handle.
fn parts(o: &Value) -> Option<(String, i64)> {
    let Value::Dict(d) = o else { return None };
    let g = d.lock().unwrap();
    match (
        g.get(&juv_rt::RtKey::Str("__fobj".to_string())),
        g.get(&juv_rt::RtKey::Str("__foid".to_string())),
    ) {
        (Some(Value::Str(k)), Some(Value::Int(i))) => Some((k.clone(), *i)),
        _ => None,
    }
}

/// Appel distant générique → `Value` (forme `-> any`).
fn remote(
    kind: &str,
    id: i64,
    name: &str,
    args: &[Value],
    named: &[(String, Value)],
    line: u32,
) -> Result<Value, EvalError> {
    let res = match kind {
        "py" => crate::pyworker::call_method(id, name, args, named, line),
        "js" => crate::jsworker::call_method(id, name, args, named, line),
        "ruby" | "php" | "java" | "dotnet" => crate::langworker::call_method(kind, id, name, args, named, line),
        _ => return Err(EvalError::new(juv_rt::terr!("unknown handle '{kind}'", "handle '{kind}' inconnu"), line)),
    };
    res.and_then(|j| crate::pyconv::to_value(j, "any", name, line))
}

/// `Some(..)` if `o` is a handle — remote `h.m(args)`.
pub fn call_method(
    o: &Value,
    name: &str,
    args: &[Value],
    named: &[(String, Value)],
    line: u32,
) -> Option<Result<Value, EvalError>> {
    let (kind, id) = parts(o)?;
    Some(remote(&kind, id, name, args, named, line))
}

/// `h[k]` → `__getitem__` distant.
pub fn index(o: &Value, k: &Value, line: u32) -> Option<Result<Value, EvalError>> {
    let (kind, id) = parts(o)?;
    Some(remote(&kind, id, "__getitem__", &[k.clone()], &[], line))
}

/// `h[k] = v` → `__setitem__` distant (rend `none`).
pub fn set_index(
    o: &Value,
    k: &Value,
    v: &Value,
    line: u32,
) -> Option<Result<Value, EvalError>> {
    let (kind, id) = parts(o)?;
    Some(remote(
        &kind,
        id,
        "__setitem__",
        &[k.clone(), v.clone()],
        &[],
        line,
    ))
}

/// `h.attr` → lecture de propriété distante (`{"h":id,"g":name}`).
pub fn attr_get(
    o: &Value,
    name: &str,
    line: u32,
) -> Option<Result<Value, EvalError>> {
    let (kind, id) = parts(o)?;
    let res = match kind.as_str() {
        "py" => crate::pyworker::get_prop(id, name, line),
        "js" => crate::jsworker::get_prop(id, name, line),
        "ruby" | "php" | "java" | "dotnet" => crate::langworker::get_prop(kind.as_str(), id, name, line),
        _ => return None,
    };
    Some(res.and_then(|j| crate::pyconv::to_value(j, "any", name, line)))
}
