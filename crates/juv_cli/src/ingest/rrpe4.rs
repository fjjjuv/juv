//! Appels R (T3) — `f(a, k=v)` (named → `Pair`), routage
//! builtins (`length`→`len`, `paste`→concat, `sapply`→`map`,
//! `c`/`list`→List/Dict by name, `seq`/`rep`/`substr`/`head`…).

use super::jsj::*;
use super::rrp::P;
use juv_eval::json_parse::Json;

/// Call arg: `k = v` → `Pair` (only if `k` is a Name —
/// `=` in an R call is naming, not assigning).
pub fn arg(p: &mut P) -> Result<Json, String> {
    if p.at_op("...") {
        p.i += 1; // `...` in a call → ignored (v0)
        return Ok(Json::Null);
    }
    let e = super::rrpe::expr(p, 0)?;
    if p.at_op("=") {
        p.i += 1;
        if super::pyexpr::tag(&e) == "Name" {
            let v = super::rrpe::expr(p, 0)?;
            return Ok(obj("Pair", &[("k", e), ("v", v)]));
        }
        return Err(juv_rt::terr!("`k = v` with simple `k` expected", "`k = v` avec `k` simple attendu"));
    }
    Ok(e)
}

fn one() -> Json {
    obj("Const", &[("v", jn(1.0))])
}

/// True if all args are named `Pair`s.
fn all_named(a: &[Json]) -> bool {
    !a.is_empty() && a.iter().all(|x| super::pyexpr::tag(x) == "Pair")
}

fn kv(m: &Json, k: &str) -> Json {
    super::pyexpr::get(m, k).cloned().unwrap_or(Json::Null)
}

/// `Dict` from `Pair`s; non-Pair args → List (R `list`).
fn dict_or_list(a: Vec<Json>) -> Json {
    if all_named(&a) {
        let (ks, vs): (Vec<_>, Vec<_>) =
            a.iter().map(|p| (kv(p, "k"), kv(p, "v"))).unzip();
        let ks = ks.into_iter().map(|k| {
            obj("Const", &[("v", super::pyexpr::get(&k, "id")
                .cloned().unwrap_or(Json::Null))])
        }).collect();
        obj("Dict", &[("ks", Json::Arr(ks)), ("vs", Json::Arr(vs))])
    } else {
        obj("List", &[("elts", Json::Arr(a))])
    }
}

/// `str` fold with separator `sep` (`paste`/`paste0`/`cat`).
fn concat(a: Vec<Json>, sep: &str) -> Json {
    let mut it = a.into_iter().map(|x| call(name("str"), vec![x]));
    let mut e = it.next().unwrap_or_else(||
        obj("Const", &[("v", Json::Str(String::new()))]));
    for x in it {
        if !sep.is_empty() {
            e = bin(e, "Add", obj("Const", &[("v", js(sep))]));
        }
        e = bin(e, "Add", x);
    }
    e
}

/// Appels R → builtins/astuces Juv.
pub fn call_of(f: &Json, a: Vec<Json>) -> Result<Json, String> {
    let n = super::jlpe5::name_of(f);
    match (n.as_str(), a.as_slice()) {
        ("c" | "list" | "data.frame", _) => Ok(dict_or_list(a)),
        ("paste", _) => Ok(concat(a, " ")),
        ("paste0", _) => Ok(concat(a, "")),
        ("cat", _) => Ok(call(name("rprint"), vec![concat(a, " ")])),
        ("print", [x]) => Ok(call(name("print"), vec![x.clone()])),
        ("print", _) => Ok(call(name("print"), vec![concat(a, " ")])),
        ("sprintf" | "format" | "str_interp", _) =>
            Ok(call(name("rformat"), a)),
        ("substr" | "substring", [s, lo, hi, ..]) => {
            let l = bin(lo.clone(), "Sub",
                obj("Const", &[("v", jn(1.0))]));
            Ok(obj("Sub", &[("v", s.clone()), ("s", obj("Slice",
                &[("lo", l), ("hi", hi.clone()), ("st", Json::Null)]))]))
        }
        ("nchar" | "nrow", [v]) => Ok(call(name("len"), vec![v.clone()])),
        ("ncol", [v]) => Ok(call(name("len"),
            vec![call(name("lget"), vec![v.clone(), one()])])),
        ("mean", [v]) => Ok(bin(call(name("sum"), vec![v.clone()]),
            "Div", call(name("len"), vec![v.clone()]))),
        ("seq" | "seq_len", [_, ..]) => super::rrpe5::seq_of(&n, a),
        ("seq_along", [v]) => Ok(call(name("range"), vec![
            obj("Const", &[("v", jn(1.0))]),
            bin(call(name("len"), vec![v.clone()]), "Add",
                obj("Const", &[("v", jn(1.0))])),
        ])),
        ("rep", [v, n2]) => Ok(bin(v.clone(), "Mult", n2.clone())),
        ("sapply" | "lapply" | "vapply", [v, f, ..]) => {
            // `sapply(it, fn)` R ↔ `map(fn, it)` Juv.
            Ok(call(name("map"), vec![f.clone(), v.clone()]))
        }
        ("rev" | "reverse", [v]) =>
            Ok(call(name("reverse"), vec![v.clone()])),
        ("sort", [v]) => Ok(call(name("sorted"), vec![v.clone()])),
        ("unique", [v]) => Ok(call(name("list"),
            vec![call(name("set"), vec![v.clone()])])),
        ("names", [v]) => Ok(call(name("keys"), vec![v.clone()])),
        ("unlist", [v]) => Ok(call(name("values"), vec![v.clone()])),
        ("head", [v, n2]) => Ok(obj("Sub", &[("v", v.clone()),
            ("s", obj("Slice", &[("lo", obj("Const", &[("v", jn(0.0))])),
                ("hi", n2.clone()), ("st", Json::Null)]))])),
        ("tail", [v, n2]) => Ok(obj("Sub", &[("v", v.clone()),
            ("s", obj("Slice", &[
                ("lo", bin(call(name("len"), vec![v.clone()]),
                    "Sub", n2.clone())),
                ("hi", call(name("len"), vec![v.clone()])),
                ("st", Json::Null)]))])),
        // Unknown name → raw call (user functions).
        _ => Ok(super::rrpe5::fallback(&n, a.clone())
            .unwrap_or_else(|| call(name(&n), a))),
    }
}
