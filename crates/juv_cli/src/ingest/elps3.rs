//! Patterns Elixir — `clauses` (`pat [when g] -> stmts`),
//! `pat_chain`/`pat_chain_expr` (`case`→If/IfExp), `merge_clauses`
//! (multi-clause `def`→`Fn`+internal `if`), `tailify` (return
//! implicite), `destructure` (`{a,b}`/`[h|t]`=v), `fn_`→Lambda.

use super::jsj::*;
use super::elp::P;
use juv_eval::json_parse::Json;

/// `pat [when g] -> stmts` clauses until `end` (consumed).
/// `cond`: `pat` = condition-expr (no pattern).
pub fn clauses(
    p: &mut P,
) -> Result<Vec<(Json, Option<Json>, Vec<Json>)>, String> {
    p.nl();
    if p.kw("do") {
        p.i += 1;
    }
    let mut cs = vec![];
    loop {
        p.semi();
        if p.kw("end") {
            p.i += 1;
            break;
        }
        let pat = super::elpe::expr(p, 0)?;
        let g = if p.kw("when") {
            p.i += 1;
            Some(super::elpe::expr(p, 0)?)
        } else {
            None
        };
        p.nl();
        p.op("->")?;
        let mut body = vec![];
        loop {
            p.semi();
            if p.at_end() {
                break;
            }
            // Clause suivante ? `expr ->` en lookahead (un stmt
            // body never ends with `->`).
            let save = p.i;
            if super::elpe::expr(p, 0).is_ok() && p.at_op("->") {
                p.i = save;
                break;
            }
            p.i = save;
            body.extend(super::elpb::stmt(p)?);
            p.semi();
            if p.at_end() {
                break;
            }
        }
        cs.push((pat, g, body));
        p.semi();
    }
    Ok(cs)
}

/// Condition + bindings d'un `pat` vs `scr` (exprs) →
/// (cond Option, binds Vec<stmt>).
pub(super) fn pat_parts_pub(
    scr: &Json,
    pat: &Json,
) -> (Option<Json>, Vec<Json>) {
    use super::pyexpr::{arr, get, s, tag};
    match tag(pat) {
        "Name" => {
            let n = s(pat, "id");
            if n == "_" {
                (None, vec![])
            } else {
                (None, vec![obj("Assign", &[("tg",
                    Json::Arr(vec![pat.clone()])), ("v", scr.clone())])])
            }
        }
        "Const" => (Some(cmp(scr.clone(), "Eq", pat.clone())), vec![]),
        "List" => {
            let es = arr(pat, "elts").to_vec();
            // `type` d'abord : `len(int)` jetterait sinon (B32).
            let mut cond = super::elps9::and2(
                cmp(call(name("type"), vec![scr.clone()]), "Eq",
                    obj("Const", &[("v", js("list"))])),
                cmp(call(name("len"), vec![scr.clone()]), "Eq",
                    obj("Const", &[("v", jn(es.len() as f64))])));
            let mut binds = vec![];
            for (i, e) in es.iter().enumerate() {
                let sub = obj("Sub", &[("v", scr.clone()),
                    ("s", obj("Const", &[("v", jn(i as f64))]))]);
                let (c2, b2) = pat_parts_pub(&sub, e);
                if let Some(c2) = c2 {
                    cond = obj("BoolOp", &[("op", js("And")),
                        ("vals", Json::Arr(vec![cond, c2]))]);
                }
                binds.extend(b2);
            }
            (Some(cond), binds)
        }
        "BinOp" if s(pat, "op") == "Add" => {
            // `[h] ++ t` = cons `[h | t]` → len≥1 + h=0, t=1:.
            let l = get(pat, "l").cloned().unwrap_or(Json::Null);
            let r = get(pat, "r").cloned().unwrap_or(Json::Null);
            let (h, t) = if tag(&l) == "List" {
                (arr(&l, "elts").first().cloned().unwrap_or(Json::Null), r)
            } else {
                (l, r)
            };
            let mut cond = super::elps9::and2(
                cmp(call(name("type"), vec![scr.clone()]), "Eq",
                    obj("Const", &[("v", js("list"))])),
                cmp(call(name("len"), vec![scr.clone()]),
                    "GtE", obj("Const", &[("v", jn(1.0))])));
            let mut binds = vec![];
            for (sub, p2) in [
                (obj("Sub", &[("v", scr.clone()),
                    ("s", obj("Const", &[("v", jn(0.0))]))]), h),
                (obj("Sub", &[("v", scr.clone()), ("s",
                    obj("Slice", &[("lo",
                        obj("Const", &[("v", jn(1.0))])),
                        ("hi", Json::Null), ("st", Json::Null)]))]), t),
            ] {
                let (c2, b2) = pat_parts_pub(&sub, &p2);
                if let Some(c2) = c2 {
                    cond = obj("BoolOp", &[("op", js("And")),
                        ("vals", Json::Arr(vec![cond, c2]))]);
                }
                binds.extend(b2);
            }
            (Some(cond), binds)
        }
        "Dict" => {
            // `type(scr)=="dict"` puis `k in scr` par clé — sinon
            // `_p0["k"]` jette sur clé absente au lieu d'elif (B32).
            let mut cond = Some(cmp(
                call(name("type"), vec![scr.clone()]), "Eq",
                obj("Const", &[("v", js("dict"))])));
            let mut binds = vec![];
            for (k, v) in arr(pat, "ks").iter().zip(arr(pat, "vs")) {
                cond = Some(super::elps9::and2(cond.unwrap(),
                    cmp(k.clone(), "In", scr.clone())));
                let sc = obj("Sub", &[("v", scr.clone()),
                    ("s", k.clone())]);
                let (c2, b2) = pat_parts_pub(&sc, v);
                if let Some(c2) = c2 {
                    cond = Some(super::elps9::and2(cond.unwrap(), c2));
                }
                binds.extend(b2);
            }
            (cond, binds)
        }
        _ => (Some(cmp(scr.clone(), "Eq", pat.clone())), vec![]),
    }
}

// `pat_chain`/`pat_chain_expr` : `elps9.rs`.

