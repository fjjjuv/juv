//! Désucrages composés JS (suite de `jsm3.rs`) : `mset` relai,
//! `flat` → reduce+lambda, `map_idx` → comprehension.

use super::jsj::{call, cmp, js, name, obj};
use juv_eval::json_parse::Json;

/// Map/Set : `set`/`add`/`delete` → `jsm4::mset` (gardes de
/// type — a class method can carry the same name).
pub fn mset(recv: Json, a: &[Json], m: &str) -> Result<Json, String> {
    super::jsm4::mset(recv, a, m)
}

/// `a.flat()` → `reduce((λ_a _s: _a + (_s if list else [_s])),
/// a, [])` — one level (Juv has no multi-for comprehension).
pub fn flat(recv: Json) -> Json {
    let lt = cmp(call(name("type"), vec![name("_fs")]), "Eq",
        obj("Const", &[("v", js("list"))]));
    let inner = obj("IfExp", &[("test", lt), ("b", name("_fs")),
        ("o", obj("List", &[("elts", Json::Arr(vec![name("_fs")]))]))]);
    let add = obj("BinOp", &[("l", name("_fa")), ("op", js("Add")),
        ("r", inner)]);
    let lam = obj("Lambda", &[("v", add),
        ("args", Json::Arr(vec![js("_fa"), js("_fs")]))]);
    call(name("reduce"), vec![lam, recv,
        obj("List", &[("elts", Json::Arr(vec![]))])])
}

/// `a.map((v, i) => e)` — `enumerate` donne `[idx, val]` →
/// cible `[i, v]` (lie i=idx, v=val — ordre lambda respecté).
pub fn map_idx(recv: Json, lam: Json) -> Json {
    let (p0, p1) = match super::pyexpr::arr(&lam, "args") {
        [Json::Str(a), Json::Str(b)] => (a.clone(), b.clone()),
        _ => return lam,
    };
    let tg = obj("List", &[("elts", Json::Arr(vec![name(&p1), name(&p0)]))]);
    let it = call(name("enumerate"), vec![recv]);
    let e = super::pyexpr::get(&lam, "v").unwrap().clone();
    obj("Comp", &[("set", Json::Bool(false)), ("e", e),
        ("gs", Json::Arr(vec![Json::Arr(vec![tg, it, Json::Arr(vec![])])]))])
}
