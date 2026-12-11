//! Méthodes d'instance JS — désucrages composés (`jsm2::inst`) :
//! `slice`→`Sub`, in-place `sort`→IfExp, `reverse`→walrus,
//! `find`/`findIndex`→lambda over filter/map.

use super::jsj::{bin, call, cmp, jn, js, name, obj};
use super::jsm::{ncall, one};
use juv_eval::json_parse::Json;

/// `Array.*` — `isArray` → `type(x) == "list"` (`isinstance`
/// requires a class), `from` → `list`, `of` → `[a, …]`.
pub fn array(m: &str, a: Vec<Json>) -> Result<Json, String> {
    Ok(match m {
        "isArray" => {
            let ty = call(name("type"), vec![one(&a, m)?]);
            cmp(ty, "Eq", obj("Const", &[("v", js("list"))]))
        }
        "from" => ncall("list", a),
        "of" => obj("List", &[("elts", Json::Arr(a))]),
        _ => return Err(format!("Array.{m} v0")),
    })
}

/// `Array(…)`/`new Array(…)` → littéral (`Array(n)` → `[0]*n`).
pub fn arr_lit(mut a: Vec<Json>) -> Json {
    if a.len() == 1 {
        let z = obj("Const", &[("v", jn(0.0))]);
        let l = obj("List", &[("elts", Json::Arr(vec![z]))]);
        return bin(l, "Mult", a.pop().unwrap());
    }
    obj("List", &[("elts", Json::Arr(a))])
}

/// `{p[0]: p[1] for p in src}` — `Object.fromEntries`/`new Map`.
pub fn dcomp(src: Json) -> Json {
    let kv = |i: usize| obj("Sub",
        &[("v", name("_mp")), ("s", obj("Const", &[("v", jn(i as f64))]))]);
    let g = Json::Arr(vec![name("_mp"), src, Json::Arr(vec![])]);
    obj("DComp", &[("k", kv(0)), ("v", kv(1)), ("gs", Json::Arr(vec![g]))])
}

/// `a.map(f)` — 2-param lambda `(v, i)` → comprehension
/// `[e for i, v in enumerate(a)]`; else raw `map(f, a)`.
pub fn map(recv: Json, f: Json) -> Json {
    if super::pyexpr::tag(&f) == "Lambda"
        && super::pyexpr::arr(&f, "args").len() == 2
    {
        map_idx(recv, f)
    } else {
        ncall("map", vec![f, recv])
    }
}

/// `a.slice(lo, hi)` → `a[lo:hi]` — bornes optionnelles.
pub fn slice(recv: Json, a: &[Json]) -> Json {
    let g = |i: usize| a.get(i).cloned().unwrap_or(Json::Null);
    obj("Sub", &[("v", recv), ("s", obj("Slice",
        &[("lo", g(0)), ("hi", g(1)), ("st", Json::Null)]))])
}

/// `a.sort()` → `(a if sort(a) is none else a)` — receveur
/// persistent (Name/Sub/Attr = same Arc); anonymous → `sorted`
/// (a literal re-evaluated per branch wouldn't keep the sort).
pub fn sort(recv: Json) -> Json {
    if !matches!(super::pyexpr::tag(&recv), "Name" | "Sub" | "Attr") {
        return ncall("sorted", vec![recv]);
    }
    let n = obj("Const", &[("v", Json::Null)]);
    obj("IfExp", &[("test", cmp(ncall("sort", vec![recv.clone()]), "Is", n)),
        ("b", recv.clone()), ("o", recv)])
}

/// `a.reverse()` — name rebind via walrus, plain `reverse` else.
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
/// `findIndex` same with `index`/`-1` over `map(f,a)`.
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
    call(lam, vec![ncall(if m == "find" { "filter" } else { "map" },
        vec![f, recv])])
}

/// `s.padStart(n, f)` → `(f * max(0, n-len(s))) + s` ; `padEnd` → `s + (f*…)`.
pub fn pad(recv: Json, a: &[Json], end: bool) -> Json {
    let n = a.first().cloned().unwrap_or(Json::Null);
    let f = a.get(1).cloned()
        .unwrap_or_else(|| obj("Const", &[("v", js(" "))]));
    let z = obj("Const", &[("v", jn(0.0))]);
    let ln = call(name("len"), vec![recv.clone()]);
    let d = obj("BinOp", &[("l", n), ("op", js("Sub")), ("r", ln)]);
    let rep = obj("BinOp", &[("l", f),
        ("op", js("Mult")), ("r", call(name("max"), vec![z, d]))]);
    let (l, r) = if end { (recv, rep) } else { (rep, recv) };
    obj("BinOp", &[("op", js("Add")), ("l", l), ("r", r)])
}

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
