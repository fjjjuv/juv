//! Méthodes d'instance JS — désucrages composés (`jsm2::inst`) :
//! `slice`→`Sub`, `sort` in-place→IfExp, `reverse`→walrus,
//! `find`/`findIndex`→lambda sur filter/map.

use super::jsj::{call, cmp, jn, js, name, obj};
use super::jsm::ncall;
use juv_eval::json_parse::Json;

/// `a.slice(lo, hi)` → `a[lo:hi]` — bornes optionnelles.
pub fn slice(recv: Json, a: &[Json]) -> Json {
    let g = |i: usize| a.get(i).cloned().unwrap_or(Json::Null);
    obj("Sub", &[("v", recv), ("s", obj("Slice",
        &[("lo", g(0)), ("hi", g(1)), ("st", Json::Null)]))])
}

/// `a.sort()` mute ET rend a → `(a if sort(a) is none else a)`.
pub fn sort(recv: Json) -> Json {
    let n = obj("Const", &[("v", Json::Null)]);
    obj("IfExp", &[("test", cmp(ncall("sort", vec![recv.clone()]), "Is", n)),
        ("b", recv.clone()), ("o", recv)])
}

/// `a.reverse()` — pas d'in-place : rebind du nom via walrus
/// (`w(id, reverse(id))`), pur `reverse` sur un non-Name.
pub fn reverse(recv: Json) -> Json {
    if super::pyexpr::tag(&recv) == "Name" {
        let id = super::pyexpr::s(&recv, "id");
        obj("Walrus", &[("n", js(id)),
            ("v", ncall("reverse", vec![recv]))])
    } else {
        ncall("reverse", vec![recv])
    }
}

/// `a.find(f)` → `(lambda _fl: _fl[0] if _fl else none)(filter(f,a))` ;
/// `findIndex` idem avec `index`/`-1` sur `map(f,a)`.
pub fn find(recv: Json, m: &str, f: Json) -> Json {
    let (l, t) = (name("_fl"), obj("Const", &[("v", Json::Bool(true))]));
    let nul = obj("Const", &[("v", Json::Null)]);
    let body = if m == "find" {
        obj("IfExp", &[("test", l.clone()), ("o", nul),
            ("b", obj("Sub", &[("v", l),
                ("s", obj("Const", &[("v", jn(0.0))]))]))])
    } else {
        obj("IfExp", &[("test", cmp(t.clone(), "In", l.clone())),
            ("b", ncall("index", vec![l, t])),
            ("o", obj("Const", &[("v", jn(-1.0))]))])
    };
    let lam = obj("Lambda",
        &[("args", Json::Arr(vec![js("_fl")])), ("v", body)]);
    let op = if m == "find" { "filter" } else { "map" };
    call(lam, vec![ncall(op, vec![f, recv])])
}
