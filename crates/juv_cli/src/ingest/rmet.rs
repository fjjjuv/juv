//! `recv.m(args)` — méthodes std → builtins Juv :
//! `len`/`push`/`pop`/`insert`/`remove`/`contains`/`iter`/
//! `enumerate`/`map`/`filter`/`collect`/`sum`/`sort`/`rev`,
//! String (`parse`/`trim`/`to_uppercase`/`split`/`replace`/`chars`/
//! `to_string`/`push_str`), Option (`unwrap`/`is_some`/`unwrap_or`),
//! num (`abs`/`sqrt`/`floor`…). Inconnu → `attr` (méthode de
//! class emitted by `impl`).

use super::jsj::{bin, call, cmp, js, name, obj};
use super::rc::P;
use juv_eval::json_parse::Json;

fn a1(a: &[Json], m: &str) -> Result<Json, String> {
    a.first()
        .cloned()
        .ok_or_else(|| juv_rt::terr!("`.{m}(…)` expects an argument", "`.{m}(…)` attend un argument"))
}

/// `recv.m(args)` → routed Json node. Known-struct receiver
/// + `impl` method → native `p.m()` call (short-circuits
/// the table — a user `sum`/`len` method wins).
pub fn method(
    p: &mut P,
    v: Json,
    m: &str,
    a: Vec<Json>,
) -> Result<Json, String> {
    if super::pyexpr::tag(&v) == "Name" {
        let n = super::pyexpr::s(&v, "id");
        if let Some(t) = p.tys.get(n) {
            if p.smeths.get(t).is_some_and(|s| s.contains(m)) {
                return Ok(call(super::jsj::attr(v, m), a));
            }
        }
    }
    let c = |f: &str, mut x: Vec<Json>| {
        let mut g = vec![v.clone()];
        g.append(&mut x);
        call(name(f), g)
    };
    let r = match m {
        "len" => c("len", vec![]),
        "count" if a.is_empty() => c("len", vec![]),
        "count" => c("count", vec![a1(&a, m)?]),
        "is_empty" => cmp(call(name("len"), vec![v.clone()]),
            "Eq", super::rlx::jnc(0.0)),
        "push" => c("push", vec![a1(&a, m)?]),
        "pop" => c("rpop", a),
        "insert" => c("rinsert", a),
        "remove" => c("rremove", a),
        "clear" => c("rclear", vec![]),
        "get" => c("at", vec![a1(&a, m)?]),
        "first" => c("at", vec![super::rlx::jnc(0.0)]),
        "last" => c("at", vec![super::rlx::jnc(-1.0)]),
        "contains" => cmp(a1(&a, m)?, "In", v),
        "iter" | "iter_mut" | "into_iter" | "cloned" | "copied"
        | "by_ref" | "as_slice" | "as_str" | "as_mut" | "as_ref"
        | "into" | "to_owned" | "clone" | "ok" | "err" => v,
        "enumerate" => c("enumerate", vec![]),
        "map" => call(name("map"), vec![a1(&a, m)?, v]),
        "filter" => call(name("filter"), vec![a1(&a, m)?, v]),
        "flat_map" => return Err(juv_rt::terr!("`flat_map` not supported (v0)", "`flat_map` non supporté (v0)")),
        "collect" => c("list", vec![]),
        "rev" => c("reverse", vec![]),
        "sum" => c("sum", vec![]),
        "min" | "max" if a.is_empty() => c(m, vec![]),
        "sort" => c("sort", vec![]),
        "reverse" => self_assign(v.clone(), call(name("reverse"), vec![v]))?,
        "extend" | "append" => c("extend", vec![a1(&a, m)?]),
        "concat" => bin(v, "Add", a1(&a, m)?),
        "to_string" | "to_lowercase" | "to_uppercase" => match m {
            "to_string" => c("str", vec![]),
            "to_lowercase" => c("lower", vec![]),
            _ => c("upper", vec![]),
        },
        "parse" => c("rparse", vec![]),
        "trim" => c("strip", vec![]),
        "trim_start" => c("lstrip", vec![]),
        "trim_end" => c("rstrip", vec![]),
        "chars" | "bytes" => c("list", vec![]),
        "split" => c("split", a),
        "split_whitespace" => c("split", vec![]),
        "starts_with" => c("startswith", vec![a1(&a, m)?]),
        "ends_with" => c("endswith", vec![a1(&a, m)?]),
        "replace" => c("replace", a),
        "repeat" => bin(v, "Mult", a1(&a, m)?),
        "push_str" | "push_char" =>
            self_assign(v.clone(), bin(v, "Add", a1(&a, m)?))?,
        "is_some" => cmp(v, "NotEq", obj("Const", &[("v", Json::Null)])),
        "is_none" => cmp(v, "Eq", obj("Const", &[("v", Json::Null)])),
        "unwrap" | "expect" => c("runwrap", vec![]),
        "unwrap_or" => obj("IfExp", &[("b", v.clone()),
            ("test", cmp(v, "NotEq", obj("Const", &[("v", Json::Null)]))),
            ("o", a1(&a, m)?)]),
        "unwrap_or_else" => obj("IfExp", &[("b", v.clone()),
            ("test", cmp(v, "NotEq", obj("Const", &[("v", Json::Null)]))),
            ("o", call(a1(&a, m)?, vec![]))]),
        "is_ok" => c("risok", vec![]),
        "is_err" => c("riserr", vec![]),
        "abs" => c("abs", vec![]),
        "sqrt" => c("sqrt", vec![]),
        "floor" => c("floor", vec![]),
        "ceil" => c("ceil", vec![]),
        "round" => c("round", vec![]),
        "pow" | "powf" | "powi" => bin(v, "Pow", a1(&a, m)?),
        "min" | "max" => c(m, vec![a1(&a, m)?]),
        "signum" => c("sign", vec![]),
        "keys" => c("keys", vec![]),
        "values" => c("values", vec![]),
        "or_insert" | "or_default" => c("setdefault", a),
        "or_insert_with" => c("rsetdef", a),
        "take" => c("rtake", vec![]),
        _ => return Ok(call(super::jsj::attr(v, m), a)),
    };
    Ok(r)
}

/// `v.m(…)` in place → `Walrus` (`v = <expr>` — `Name` target).
fn self_assign(v: Json, w: Json) -> Result<Json, String> {
    if super::pyexpr::tag(&v) != "Name" {
        return Err(juv_rt::terr!("in-place method: `Name` target required (v0)", "méthode en place : cible `Name` requise (v0)"));
    }
    let n = super::pyexpr::s(&v, "id");
    Ok(obj("Walrus", &[("n", js(n)), ("v", w)]))
}
