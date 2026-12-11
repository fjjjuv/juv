//! `arr.forEach(cb)` en position statement (`jsp`) → boucle
//! `for` Juv : lambda 1-arg `v=>e` → `for v in arr: e` ;
//! named callback → `for _fe in arr: cb(_fe)`.

use super::jsj::{call, name, obj};
use super::pyexpr::{arr, get, s, tag};
use juv_eval::json_parse::Json;

/// `Some(For)` if `e` is `__forEach(it, cb)`; `None` else
/// (or multi-arg lambda — downstream errors on unknown `__forEach`).
pub fn for_each(e: &Json) -> Result<Option<Json>, String> {
    if tag(e) != "Call" {
        return Ok(None);
    }
    let Some(f) = get(e, "f") else { return Ok(None) };
    if tag(f) != "Name" || s(f, "id") != "__forEach" {
        return Ok(None);
    }
    let [it, cb] = arr(e, "a") else { return Ok(None) };
    // Lambda `[x]` → target `x` + inlined body; else `_fe`+call.
    let lam = match arr(cb, "args") {
        [Json::Str(x)] if tag(cb) == "Lambda" => Some(x.clone()),
        _ => None,
    };
    let (tg, body) = if let Some(x) = lam {
        (
            name(&x),
            vec![obj("ExprStmt", &[("v", get(cb, "v").cloned().unwrap_or(Json::Null))])],
        )
    } else {
        (
            name("_fe"),
            vec![obj("ExprStmt", &[("v", call(cb.clone(), vec![name("_fe")]))])],
        )
    };
    Ok(Some(obj(
        "For",
        &[("tg", tg), ("it", it.clone()),
          ("body", Json::Arr(body)), ("ore", Json::Arr(vec![]))],
    )))
}
