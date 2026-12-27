//! `case` pattern chains (extracted from `elps3`, ≤150):
//! `pat_chain` → `If` imbriqués (stmt, ore=clause suivante),
//! `pat_chain_expr` → nested `IfExp`s (1 value/clause).

use super::jsj::*;
use juv_eval::json_parse::Json;

/// `a && b` (BoolOp And).
pub(super) fn and2(a: Json, b: Json) -> Json {
    obj("BoolOp", &[("op", js("And")), ("vals", Json::Arr(vec![a, b]))])
}

/// Remplace chaque `Name(n)` de `j` par `e` (clone) — récursif.
fn subst_expr(j: &mut Json, n: &str, e: &Json) {
    match j {
        Json::Obj(o) => {
            if matches!(o.get("t"), Some(Json::Str(t)) if t == "Name")
                && matches!(o.get("id"), Some(Json::Str(i)) if i == n)
            {
                *j = e.clone();
                return;
            }
            for v in o.values_mut() {
                subst_expr(v, n, e);
            }
        }
        Json::Arr(a) => a.iter_mut().for_each(|v| subst_expr(v, n, e)),
        _ => {}
    }
}

/// Le guard `when` s'évalue AVANT les binds du corps : substitue
/// chaque `Name` lié par un bind `Assign` par son accès (`r` →
/// `_p0["rayon"]`) — sinon `type(r)` lue avant assign (B32).
pub(super) fn guard_subst(g: &mut Json, binds: &[Json]) {
    for b in binds {
        if super::pyexpr::tag(b) != "Assign" {
            continue;
        }
        let (Some(tg), Some(v)) =
            (super::pyexpr::get(b, "tg"), super::pyexpr::get(b, "v"))
        else {
            continue;
        };
        let tgs: Vec<Json> = match tg {
            Json::Arr(a) => a.clone(),
            x => vec![x.clone()],
        };
        for t in tgs {
            if super::pyexpr::tag(&t) == "Name" {
                subst_expr(g, super::pyexpr::s(&t, "id"), v);
            }
        }
    }
}

/// `case scr do pats -> …` → chained `If` (stmt — ore=next).
pub fn pat_chain(
    scr: &Json,
    cs: &[(Json, Option<Json>, Vec<Json>)],
) -> Result<Json, String> {
    let mut out: Option<Json> = None;
    for (pat, g, body) in cs.iter().rev() {
        let (cond, binds) = super::elps3::pat_parts_pub(scr, pat);
        let mut g = g.clone();
        if let Some(gx) = g.as_mut() {
            guard_subst(gx, &binds);
        }
        let c = match (cond, &g) {
            (Some(c), Some(g)) => obj("BoolOp", &[("op", js("And")),
                ("vals", Json::Arr(vec![c, g.clone()]))]),
            (Some(c), None) => c,
            (None, Some(g)) => g.clone(),
            _ => obj("Const", &[("v", Json::Bool(true))]),
        };
        let mut b = binds;
        b.extend(body.clone());
        out = Some(obj("If", &[
            ("test", c),
            ("body", Json::Arr(b)),
            ("ore", Json::Arr(out.map(|x| vec![x])
                .unwrap_or_default())),
        ]));
    }
    out.ok_or(juv_rt::terr!("`case` empty", "`case` vide"))
}

/// `case` as expr → chained `IfExp` (each clause = 1 value).
pub fn pat_chain_expr(
    scr: &Json,
    cs: &[(Json, Option<Json>, Vec<Json>)],
) -> Result<Json, String> {
    let mut e = obj("Const", &[("v", Json::Null)]);
    for (pat, g, body) in cs.iter().rev() {
        let (cond, binds) = super::elps3::pat_parts_pub(scr, pat);
        if !binds.is_empty() {
            return Err(juv_rt::terr!("`case` expr with pattern binding (v0)", "`case` expr avec pattern liant (v0)"));
        }
        let c = match (cond, g) {
            (Some(c), Some(g)) => obj("BoolOp", &[("op", js("And")),
                ("vals", Json::Arr(vec![c, g.clone()]))]),
            (Some(c), None) => c,
            (None, Some(g)) => g.clone(),
            _ => obj("Const", &[("v", Json::Bool(true))]),
        };
        let v = match body.last() {
            Some(l) => super::pyexpr::get(l, "v")
                .cloned()
                .unwrap_or(Json::Null),
            _ => Json::Null,
        };
        e = obj("IfExp", &[("b", v), ("test", c), ("o", e)]);
    }
    Ok(e)
}
