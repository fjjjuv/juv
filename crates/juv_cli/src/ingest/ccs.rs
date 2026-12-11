//! Dispatch + blocs + `if`/`while`/`do` du front C.
//! `for`/`switch` → `ccs2` ; déclarations → `ccd` ; exprs → `cce`.

use super::cc::P;
use super::jsj::obj;
use super::jsl::T;
use juv_eval::json_parse::Json;

/// Stmts until `}` (consumed) or eof.
pub(super) fn block(p: &mut P) -> Result<Vec<Json>, String> {
    let mut body = vec![];
    loop {
        p.semi();
        if p.at_p(b'}') {
            p.i += 1;
            return Ok(body);
        }
        if matches!(p.peek(), T::Eof) {
            return Err(juv_rt::terr!("unclosed C block (`}}` missing)", "bloc C non fermé (`}}` manquant)"));
        }
        body.extend(stmt(p)?);
    }
}

/// Corps d'un stmt : `{B}` ou stmt nu (`if (c) x;` légal C).
pub(super) fn body(p: &mut P) -> Result<Vec<Json>, String> {
    p.semi();
    if p.at_p(b'{') {
        p.i += 1;
        block(p)
    } else {
        stmt(p)
    }
}

/// Parenthesized condition `(c)` — `if`/`while`/`for`/`switch`.
pub(super) fn paren_cond(p: &mut P) -> Result<Json, String> {
    p.nl();
    p.p(b'(')?;
    let c = super::cce::expr(p)?;
    p.p(b')')?;
    Ok(c)
}

/// `for (init; cond; step) s` — canonical → `range`, else
/// `while`-désucre. → `ccs2`.
pub fn for_(p: &mut P) -> Result<Vec<Json>, String> {
    super::ccs2::for_(p)
}

/// Un statement C → 0..n stmts Json (dispatch principal).
pub(super) fn stmt(p: &mut P) -> Result<Vec<Json>, String> {
    p.semi();
    if p.at_p(b'{') {
        p.i += 1;
        return block(p);
    }
    for (k, f) in [
        ("if", super::ccs3::if_ as fn(&mut P) -> Result<Vec<Json>, String>),
        ("while", super::ccs3::while_),
        ("do", super::ccs3::do_),
        ("for", for_),
        ("switch", super::ccs3::switch_),
    ] {
        if p.kw(k) {
            return f(p);
        }
    }
    if p.kw("return") {
        p.i += 1;
        p.nl();
        let v = if p.at_op(";") { Json::Null } else { super::cce::expr(p)? };
        p.semi();
        return Ok(vec![obj("Return", &[("v", v)])]);
    }
    if p.kw("break") || p.kw("continue") {
        let b = p.kw("break");
        p.i += 1;
        p.semi();
        return Ok(vec![obj(if b { "Break" } else { "Continue" }, &[])]);
    }
    for k in ["goto", "sizeof"] {
        if p.kw(k) {
            return Err(juv_rt::terr!("`{k}` not supported (C v0)", "`{k}` non supporté (C v0)"));
        }
    }
    if p.kw("typedef") || p.kw("enum") || p.kw("union") {
        while !p.at_op(";") && !matches!(p.peek(), T::Eof) {
            p.i += 1;
        }
        p.semi();
        return Ok(vec![]);
    }
    if p.at_type() {
        return super::ccd::decl(p);
    }
    super::cce3::expr_stmt(p)
}

/// `x++`/`x--`/`++x`/`--x` en statement → `aug`. Aussi utilisé
/// by `for`-step (`ccs2`).
pub(super) fn incdec(tg: &Json, up: bool) -> Json {
    obj("Aug", &[("tg", tg.clone()),
        ("op", super::jsj::js(if up { "Add" } else { "Sub" })),
        ("v", super::clx::jnc(1.0))])
}
