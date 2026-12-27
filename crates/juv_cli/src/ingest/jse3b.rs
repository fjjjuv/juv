//! Bas de l'échelle Pratt JS (suite de `jse3.rs`) : helpers
//! `unget`/`delete_of`/`winc`.

use super::jsj::{bin, call, cmp, jn, js, name, obj};
use juv_eval::json_parse::Json;

/// `jget(o,"k")` → `o["k"]` in target position (no call).
pub fn unget(t: Json) -> Json {
    let ok = matches!(super::pyexpr::get(&t, "f"), Some(f)
        if super::pyexpr::tag(f) == "Name"
            && super::pyexpr::s(f, "id") == "jget");
    if super::pyexpr::tag(&t) != "Call" || !ok { return t }
    let a = super::pyexpr::arr(&t, "a");
    let g = |i: usize| a.get(i).cloned().unwrap_or(Json::Null);
    obj("Sub", &[("v", g(0)), ("s", g(1))])
}

/// `delete o.k`/`o[k]` → `(jdel(o,k) is none)` ; `delete x` →
/// `false` (non-strict).
pub fn delete_of(t: Json) -> Result<Json, String> {
    let t = unget(t);
    let g = |f: &str| super::pyexpr::get(&t, f).cloned().unwrap_or(Json::Null);
    let (v, k) = match super::pyexpr::tag(&t) {
        "Attr" => (g("v"), obj("Const", &[("v", js(super::pyexpr::s(&t, "a")))])),
        "Sub" => (g("v"), g("s")),
        "Name" => return Ok(obj("Const", &[("v", Json::Bool(false))])),
        _ => return Err(juv_rt::terr!("delete : member expected (o.k / o[k])", "delete : membre attendu (o.k / o[k])")),
    };
    Ok(cmp(call(name("jdel"), vec![v, k]), "Is",
        obj("Const", &[("v", Json::Null)]))) // JS → bool
}

/// `(x := x±1)` — walrus de `++x`/`x++`.
pub fn winc(e: Json, add: bool) -> Json {
    let u = obj("Const", &[("v", jn(1.0))]);
    let op = if add { "Add" } else { "Sub" };
    obj("Walrus", &[("n", js(super::pyexpr::s(&e, "id"))),
        ("v", bin(e, op, u))])
}
