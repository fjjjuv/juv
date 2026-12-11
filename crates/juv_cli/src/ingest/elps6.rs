//! `case`/`cond`/`for`/`try`/`receive`/`with` Elixir — stmt
//! (chained `If`/`For`/`Try`) and expr (`IfExp`/`Comp`).

use super::jsj::*;
use super::elp::P;
use juv_eval::json_parse::Json;

/// `case e do pat [when g] -> … end` → chained `If` (stmt).
pub fn case_stmt(p: &mut P) -> Result<Vec<Json>, String> {
    let scr = super::elpe::expr(p, 0)?;
    let cs = super::elps3::clauses(p)?;
    Ok(vec![super::elps9::pat_chain(&scr, &cs)?])
}

/// `case` as expr → chained `IfExp` (values only, v0).
pub fn case_expr(p: &mut P) -> Result<Json, String> {
    let scr = super::elpe::expr(p, 0)?;
    let cs = super::elps3::clauses(p)?;
    super::elps9::pat_chain_expr(&scr, &cs)
}

/// `cond do c -> e ; … ; true -> e end` → If chain (stmt).
pub fn cond_stmt(p: &mut P) -> Result<Vec<Json>, String> {
    let cs = super::elps3::clauses(p)?;
    let mut out: Option<Json> = None;
    for (c, _g, body) in cs.iter().rev() {
        out = Some(obj("If", &[
            ("test", c.clone()),
            ("body", Json::Arr(body.clone())),
            ("ore", Json::Arr(out.map(|x| vec![x])
                .unwrap_or_default())),
        ]));
    }
    Ok(out.map(|x| vec![x]).unwrap_or_default())
}

/// `cond` as expr → chained `IfExp`.
pub fn cond_expr(p: &mut P) -> Result<Json, String> {
    let cs = super::elps3::clauses(p)?;
    let mut e = obj("Const", &[("v", Json::Null)]);
    for (c, _g, body) in cs.iter().rev() {
        let v = match body.last() {
            Some(l) => super::pyexpr::get(l, "v")
                .cloned()
                .unwrap_or(Json::Null),
            _ => Json::Null,
        };
        e = obj("IfExp", &[("b", v), ("test", c.clone()), ("o", e)]);
    }
    Ok(e)
}

/// `for x <- v, do: e` / `do…end` → `Comp` (expr).
pub fn for_expr(p: &mut P) -> Result<Json, String> {
    let (tg, it) = gen(p)?;
    p.nl();
    let e = if p.at_op(",") {
        p.i += 1;
        p.nl();
        if p.kw("into") {
            p.i += 1;
            if p.at_op(":") {
                p.i += 1;
            }
            super::elpe::expr(p, 0)?; // `into: x` — effacé v0
            p.nl();
            if !p.at_op(",") {
                return Err("`for` incomplet".into());
            }
            p.i += 1;
            p.nl();
        }
        if p.kw("do") {
            p.i += 1;
            if p.at_op(":") {
                p.i += 1;
            }
            super::elpe::expr(p, 0)?
        } else {
            return Err(juv_rt::terr!("`for` : `do:` expected", "`for` : `do:` attendu"));
        }
    } else {
        let mut b = super::elpb::do_block(p)?;
        p.nl();
        if p.kw("end") {
            p.i += 1;
        }
        super::elps4::tailify(&mut b);
        match b.last() {
            Some(l) => super::pyexpr::get(l, "v")
                .cloned()
                .unwrap_or(Json::Null),
            _ => Json::Null,
        }
    };
    Ok(obj("Comp", &[("set", Json::Bool(false)), ("e", e),
        ("gs", Json::Arr(vec![Json::Arr(vec![tg, it,
            Json::Arr(vec![])])]))]))
}

/// `for x <- v do … end` (stmt) → `For`.
pub fn for_stmt(p: &mut P) -> Result<Vec<Json>, String> {
    let (tg, it) = gen(p)?;
    let mut body = super::elpb::do_block(p)?;
    p.nl();
    if p.kw("end") {
        p.i += 1;
    }
    let _ = &mut body; // no tailify — stmt, no value
    Ok(vec![obj("For", &[("tg", tg), ("it", it),
        ("body", Json::Arr(body)), ("ore", Json::Arr(vec![]))])])
}

/// `pat <- iterable` → (tgt, it). Filtres `, f` sautés v0.
fn gen(p: &mut P) -> Result<(Json, Json), String> {
    p.nl();
    let tg = super::elpe::expr(p, 0)?;
    p.nl();
    if !p.at_op("<-") {
        return Err(juv_rt::terr!("`for` : `pat <- iterable` expected", "`for` : `pat <- iterable` attendu"));
    }
    p.i += 1;
    let it = super::elpe::expr(p, 0)?;
    Ok((tg, it))
}

/// `receive do pat -> e … end` → v0: first clause (mailbox
/// non simulée — `msg` non lié).
pub fn receive_stmt(p: &mut P) -> Result<Vec<Json>, String> {
    let cs = super::elps3::clauses(p)?;
    match cs.into_iter().next() {
        Some((_, _, body)) => Ok(body),
        _ => Ok(vec![]),
    }
}
pub fn receive_expr(p: &mut P) -> Result<Json, String> {
    let cs = super::elps3::clauses(p)?;
    match cs.first().and_then(|(_, _, b)| b.last()) {
        Some(l) => Ok(super::pyexpr::get(l, "v")
            .cloned()
            .unwrap_or(Json::Null)),
        _ => Ok(obj("Const", &[("v", Json::Null)])),
    }
}

// `try`/`with` : `elps7.rs`.
