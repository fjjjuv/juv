//! Chaînes de patterns `case` (extraits `elps3`, ≤150) :
//! `pat_chain` → `If` imbriqués (stmt, ore=clause suivante),
//! `pat_chain_expr` → `IfExp` imbriqués (1 valeur/clause).

use super::jsj::*;
use juv_eval::json_parse::Json;

/// `case scr do pats -> …` → `If` chaîné (stmt — ore=prochain).
pub fn pat_chain(
    scr: &Json,
    cs: &[(Json, Option<Json>, Vec<Json>)],
) -> Result<Json, String> {
    let mut out: Option<Json> = None;
    for (pat, g, body) in cs.iter().rev() {
        let (cond, binds) = super::elps3::pat_parts_pub(scr, pat);
        let c = match (cond, g) {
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
    out.ok_or("`case` vide".into())
}

/// `case` en expr → `IfExp` chaîné (chaque clause = 1 valeur).
pub fn pat_chain_expr(
    scr: &Json,
    cs: &[(Json, Option<Json>, Vec<Json>)],
) -> Result<Json, String> {
    let mut e = obj("Const", &[("v", Json::Null)]);
    for (pat, g, body) in cs.iter().rev() {
        let (cond, binds) = super::elps3::pat_parts_pub(scr, pat);
        if !binds.is_empty() {
            return Err("`case` expr avec pattern liant (v0)".into());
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
