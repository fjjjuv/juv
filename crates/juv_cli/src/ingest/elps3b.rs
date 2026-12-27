//! Patterns Elixir (suite de `elps3.rs`) : condition +
//! bindings d'un `pat` vs `scr` (exprs).

use super::jsj::{call, cmp, jn, js, name, obj};
use juv_eval::json_parse::Json;

/// Condition + bindings d'un `pat` vs `scr` (exprs) →
/// (cond Option, binds Vec<stmt>).
pub fn pat_parts_pub(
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
