//! `match e { p => b, … }` → `If` chain (stmt) or `IfExp`
//! (position expression). Patterns v0 : littéraux num/str/bool,
//! `a | b`, `lo..hi`/`lo..=hi`, `_`, `CONST` — liants,
//! `Some(..)`, tuples et gardes `if` refusés.

use super::jsj::{assign, js, name, obj};
use super::rc::P;
use juv_eval::json_parse::Json;

/// Scrutinee → (possible pre-stmt, comparison node).
fn scrut(p: &mut P) -> Result<(Option<Json>, Json), String> {
    p.nosl += 1;
    let e = super::rce::expr(p)?;
    p.nosl -= 1;
    let t = super::pyexpr::tag(&e);
    if t == "Name" || t == "Const" {
        return Ok((None, e));
    }
    let m = p.fresh();
    Ok((Some(assign(name(&m), e)), name(&m)))
}

/// A pattern → test cond (`None` = `_` wildcard/catch-all).
fn pat_cond(p: &mut P, m: &Json) -> Result<Option<Json>, String> {
    let mut conds = vec![];
    loop {
        p.nl();
        if let Some(c) = super::rcs5::one_pat(p, m)? {
            conds.push(c);
        }
        p.nl();
        if p.at_op("|") {
            p.i += 1;
        } else {
            break;
        }
    }
    Ok(conds.into_iter().reduce(|a, b| {
        obj("BoolOp", &[("op", js("Or")), ("vals", Json::Arr(vec![a, b]))])
    }))
}

/// `pat => corps ,` répétés → (cond, corps) ordonnés + joker.
fn arms<F>(
    p: &mut P,
    m: &Json,
    mut f: F,
) -> Result<(Vec<(Json, Vec<Json>)>, Vec<Json>), String>
where
    F: FnMut(&mut P) -> Result<Vec<Json>, String>,
{
    let (mut cb, mut wild) = (vec![], vec![]);
    loop {
        p.semi();
        if p.at_p(b'}') {
            p.i += 1;
            return Ok((cb, wild));
        }
        let c = pat_cond(p, m)?;
        if p.kw("if") {
            return Err(juv_rt::terr!("pattern `if` guard not supported (v0)", "garde `if` de pattern non supportée (v0)"));
        }
        p.op("=>")?;
        let b = f(p)?;
        match c {
            Some(c) => cb.push((c, b)),
            None => wild = b,
        }
        p.nl();
        if p.at_op(",") {
            p.i += 1;
        }
    }
}

/// `match e {…}` stmt → `_m = e` + `If` chain.
pub fn match_(p: &mut P) -> Result<Vec<Json>, String> {
    p.i += 1;
    let (pre, m) = scrut(p)?;
    p.p(b'{')?;
    let (cb, wild) = arms(p, &m, |p| {
        p.nl();
        if p.at_p(b'{') {
            p.i += 1;
            super::rcs::block(p)
        } else {
            Ok(vec![obj("ExprStmt", &[("v", super::rce::expr(p)?)])])
        }
    })?;
    let mut out: Vec<Json> = pre.into_iter().collect();
    // construction en montée : ore du bras k = If du bras k+1.
    let mut ore = wild;
    for (c, b) in cb.into_iter().rev() {
        ore = vec![obj("If", &[("test", c), ("body", Json::Arr(b)),
            ("ore", Json::Arr(ore))])];
    }
    out.extend(ore);
    Ok(out)
}

/// `match` in expression position → chained `IfExp`. Arm
/// bodies = single expression; simple scrutinee required.
/// (`match` already consumed by `atom`.)
pub fn match_expr(p: &mut P) -> Result<Json, String> {
    let (pre, m) = scrut(p)?;
    if pre.is_some() {
        return Err(juv_rt::terr!("`match` expression: complex scrutinee (v0)", "`match` expression : scrutinee complexe (v0)"));
    }
    p.p(b'{')?;
    let (cb, wild) = arms(p, &m, |p| Ok(vec![super::rce::expr(p)?]))?;
    let mut acc =
        wild.into_iter().next().unwrap_or(obj("Const", &[("v", Json::Null)]));
    for (c, b) in cb.into_iter().rev() {
        acc = obj("IfExp", &[("b", b[0].clone()), ("test", c), ("o", acc)]);
    }
    Ok(acc)
}
