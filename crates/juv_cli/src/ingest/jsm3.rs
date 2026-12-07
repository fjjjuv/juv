//! Méthodes d'instance JS — désucrages composés (`jsm2::inst`) :
//! `slice`→`Sub`, `sort` in-place→IfExp, `reverse`→walrus,
//! `find`/`findIndex`→lambda sur filter/map.

use super::jsj::{call, cmp, jn, js, name, obj};
use super::jsm::{ncall, one};
use juv_eval::json_parse::Json;

/// `Array.*` — `isArray` → `type(x) == "list"` (`isinstance`
/// exige une classe), `from` → `list`, `of` → `[a, …]`.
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

/// `a.map(f)` — lambda à 2 params `(v, i)` → compréhension
/// `[e for i, v in enumerate(a)]` ; sinon `map(f, a)` brut.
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

/// `s.padStart(n, f)` → `(f * max(0, n - len(s))) + s` ;
/// `padEnd` → `s + (f * …)`. `f` défaut `" "`.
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
/// type — une méthode de classe peut porter le même nom).
pub fn mset(recv: Json, a: &[Json], m: &str) -> Result<Json, String> {
    super::jsm4::mset(recv, a, m)
}

/// `a.flat()` → `reduce((λ_a _s: _a + (_s si list sinon [_s])),
/// a, [])` — un niveau (Juv n'a pas de compréhension multi-for).
pub fn flat(recv: Json) -> Json {
    let lt = cmp(call(name("type"), vec![name("_fs")]), "Eq",
        obj("Const", &[("v", js("list"))]));
    let inner = obj("IfExp", &[("test", lt), ("b", name("_fs")),
        ("o", obj("List", &[("elts", Json::Arr(vec![name("_fs")]))]))]);
    let add = obj("BinOp", &[("l", name("_fa")), ("op", js("Add")),
        ("r", inner)]);
    let lam = obj("Lambda", &[("v", add),
        ("args", Json::Arr(vec![js("_fa"), js("_fs")]))]);
    call(name("reduce"),
        vec![lam, recv, obj("List", &[("elts", Json::Arr(vec![]))])])
}

/// `a.map((v, i) => e)` — lambda à 2 params : JS passe
/// (valeur, index). `enumerate` donne `[idx, val]` → cible
/// `[i, v]` (lie i=idx, v=val — ordre lambda respecté).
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
