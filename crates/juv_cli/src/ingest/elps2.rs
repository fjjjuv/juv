//! Elixir `if`/`unless` — `If` stmt and `IfExp` expr (value —
//! `x = if c do…end`). `do…end`/`do: e`/`else:` partagés.

use super::jsj::*;
use super::elp::P;
use juv_eval::json_parse::Json;

/// `if c do a else b end` — `unl` = `unless` (cond niée).
pub fn if_common(
    p: &mut P,
    unl: bool,
    _as_expr: bool,
) -> Result<Vec<Json>, String> {
    let mut c = super::elpe::expr(p, 0)?;
    if unl {
        c = obj("UnOp", &[("op", js("Not")), ("v", c)]);
    }
    let (t, o) = then_else(p)?;
    Ok(vec![obj("If", &[
        ("test", c),
        ("body", Json::Arr(t)),
        ("ore", Json::Arr(o)),
    ])])
}

/// Expr version → `IfExp` (each branch's value).
pub fn if_common_expr(p: &mut P, unl: bool) -> Result<Json, String> {
    let mut c = super::elpe::expr(p, 0)?;
    if unl {
        c = obj("UnOp", &[("op", js("Not")), ("v", c)]);
    }
    let (t, o) = then_else(p)?;
    ifexp(c, &t, &o)
}

/// `do…end` + `else` éventuel → (then-stmts, else-stmts).
fn then_else(p: &mut P) -> Result<(Vec<Json>, Vec<Json>), String> {
    p.nl();
    let t = if p.kw("do")
        && matches!(p.at(1), super::jsl::T::Op(":"))
    {
        p.i += 2; // `do: e` (forme keyword)
        super::elpb::stmt(p)?
    } else {
        super::elpb::do_block(p)?
    };
    p.nl();
    let mut o = vec![];
    if p.kw("else") {
        p.i += 1;
        p.nl();
        if p.at_op(":") {
            p.i += 1; // `else: e`
            o = super::elpb::stmt(p)?;
        } else {
            o = super::elpb::block(p, true)?;
        }
    }
    p.nl();
    if p.kw("end") {
        p.i += 1;
    }
    // No `tailify` here — `def`/`fn` tailify their own body
    // (which descends into tail `If` branches).
    Ok((t, o))
}

/// (then, else) stmts → `IfExp` (value = last stmt).
fn ifexp(c: Json, t: &[Json], o: &[Json]) -> Result<Json, String> {
    use super::pyexpr::{get, tag};
    let val = |s: &[Json]| -> Result<Json, String> {
        match s.last() {
            Some(l) if tag(l) == "Return" || tag(l) == "ExprStmt" =>
                Ok(get(l, "v").cloned().unwrap_or(Json::Null)),
            _ => Err(juv_rt::terr!("`if` in expr: single value (v0)", "`if` en expr : valeur unique (v0)")),
        }
    };
    Ok(obj("IfExp", &[("b", val(t)?), ("test", c),
        ("o", if o.is_empty() {
            obj("Const", &[("v", Json::Null)])
        } else {
            val(o)?
        })]))
}
