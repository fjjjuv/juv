//! `def` multi-clauses → `Fn` (`_pN` + `if` interne) ou `Fn`
//! direct (1 clause params noms), `fn` → `Lambda`, `tailify`
//! (implicit return), `destructure` (`{a,b}`/`[h|t]` = v).

use super::jsj::*;
use juv_eval::json_parse::Json;

pub use super::elps4b::{destructure, tailify};

/// `(name, params-Pair, guard, body)` clauses → `Fn`.
/// 1 clause with all-`Name` params → `def f(a, b=d)`; else args
/// `_p0.._pn` + `if` chain on patterns (ore = next clause)
pub fn merge_clauses(
    name: &str,
    cs: &[(String, Vec<Json>, Option<Json>, Vec<Json>)],
) -> Result<Json, String> {
    use super::pyexpr::{s, tag};
    let is_name = |pr: &Json| {
        let k = super::pyexpr::get(pr, "k").unwrap_or(&Json::Null);
        tag(k) == "Name" && s(k, "id") != "_"
    };
    if cs.len() == 1 && cs[0].1.iter().all(&is_name) {
        let (_, ps, _, body) = &cs[0];
        let mut args = vec![];
        let mut defs = vec![];
        for pr in ps {
            let k = super::pyexpr::get(pr, "k").unwrap();
            args.push(js(s(k, "id")));
            let d = super::pyexpr::get(pr, "v").unwrap_or(&Json::Null);
            if !matches!(d, Json::Null) {
                defs.push(d.clone());
            }
        }
        return Ok(super::elps::fn_node(
            name, args, defs, body.clone()));
    }
    let n = cs.iter().map(|c| c.1.len()).max().unwrap_or(0);
    let args: Vec<Json> =
        (0..n).map(|i| js(&format!("_p{i}"))).collect();
    let mut top: Option<Json> = None;
    for (_, ps, g, body) in cs.iter().rev() {
        let (mut cond, mut binds) = (None, vec![]);
        // `pat` = bare name → the `when` talks about that name:
        // substitutes `n` → `_pN` in the guard (bind stays in body).
        let mut g = g.clone();
        for (i, pr) in ps.iter().enumerate() {
            let k = super::pyexpr::get(pr, "k").unwrap_or(&Json::Null);
            if super::pyexpr::tag(k) == "Name" {
                let pn = super::pyexpr::s(k, "id");
                if pn != "_" {
                    if let Some(g) = g.as_mut() {
                        subst_name(g, &pn, &format!("_p{i}"));
                    }
                }
            }
        }
        for (i, pr) in ps.iter().enumerate() {
            let scr = super::jsj::name(&format!("_p{i}"));
            let k = super::pyexpr::get(pr, "k").unwrap_or(&Json::Null);
            let (c, b) = super::elps3::pat_parts_pub(&scr, k);
            if let Some(c) = c {
                cond = Some(match cond {
                    None => c,
                    Some(x) => obj("BoolOp", &[("op", js("And")),
                        ("vals", Json::Arr(vec![x, c]))]),
                });
            }
            binds.extend(b);
        }
        // `r` lié par pattern → son accès dans le guard (le guard
        // précède les binds du corps — B32).
        if let Some(gx) = g.as_mut() {
            super::elps9::guard_subst(gx, &binds);
        }
        let c = match (cond, &g) {
            (Some(c), Some(g)) => obj("BoolOp", &[("op", js("And")),
                ("vals", Json::Arr(vec![c, g.clone()]))]),
            (Some(c), None) => c,
            (None, Some(g)) => g.clone(),
            _ => obj("Const", &[("v", Json::Bool(true))]),
        };
        binds.extend(body.clone());
        let msg = obj("Const", &[("v",
            Json::Str("no matching clause".into()))]);
        let ore = top.map(|x| vec![x]).unwrap_or_else(|| {
            let c = call(super::jsj::name("rpanic"), vec![msg.clone()]);
            vec![obj("ExprStmt", &[("v", c)])]
        });
        top = Some(obj("If", &[
            ("test", c),
            ("body", Json::Arr(binds)),
            ("ore", Json::Arr(ore)),
        ]));
    }
    Ok(super::elps::fn_node(
        name, args, vec![], vec![top.unwrap_or(Json::Null)]))
}

/// Replaces `Name(n)` with `Name(m)` recursively in `j`.
fn subst_name(j: &mut Json, n: &str, m: &str) {
    match j {
        Json::Obj(o) => {
            if matches!(o.get("t"), Some(Json::Str(t)) if t == "Name")
                && matches!(o.get("id"), Some(Json::Str(id)) if id == n)
            {
                o.insert("id".into(), Json::Str(m.into()));
                return;
            }
            for v in o.values_mut() {
                subst_name(v, n, m);
            }
        }
        Json::Arr(a) => {
            for v in a.iter_mut() {
                subst_name(v, n, m);
            }
        }
        _ => {}
    }
}

// `fn_` : `elps5.rs`.
// `tailify`/`destructure` : `elps4b.rs` (réexportés ci-dessus).
