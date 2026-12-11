//! Closures Rust `|a, b: T| expr` / `||e` / `move |x| e` →
//! `Lambda` (corps = expression unique ; bloc `{…}` refusé v0).

use super::jsl::T;
use super::rc::P;
use super::jsj::obj;
use juv_eval::json_parse::Json;

/// `|a, b: T| e` / `||e` → Lambda.
pub fn closure(p: &mut P) -> Result<Json, String> {
    p.i += 1; // `|` ou `||`
    let mut args = vec![];
    if !matches!(p.t.get(p.i - 1), Some(T::Op("||"))) {
        while !p.at_op("|") {
            p.nl();
            for k in ["mut", "ref", "move"] {
                if p.kw(k) {
                    p.i += 1;
                }
            }
            let T::Id(n) = p.bump() else {
                return Err(juv_rt::terr!("closure parameter expected", "paramètre de closure attendu"));
            };
            args.push(n);
            p.nl();
            if p.at_op(":") {
                p.i += 1;
                super::rct::skip_ty(p)?;
            }
            p.nl();
            if p.at_op(",") {
                p.i += 1;
            }
        }
        p.i += 1; // `|` fermant
    }
    p.nl();
    if p.at_op("->") {
        p.i += 1;
        super::rct::skip_ty(p)?;
    }
    if p.at_p(b'{') {
        return Err(juv_rt::terr!("block-bodied closure not supported (v0)", "closure à bloc non supportée (v0)"));
    }
    let v = super::rce::expr(p)?;
    Ok(obj("Lambda", &[
        ("args", Json::Arr(args.iter().map(|a| super::jsj::js(a)).collect())),
        ("v", v),
    ]))
}

/// `if c {e} else {e}` expression → `IfExp` (bras = 1 expr).
pub fn if_expr(p: &mut P) -> Result<Json, String> {
    p.nosl += 1;
    let c = super::rce::expr(p)?;
    p.nosl -= 1;
    let (a, b) = (one_expr_block(p)?, else_expr_block(p)?);
    Ok(obj("IfExp", &[("b", a), ("test", c), ("o", b)]))
}

/// `{ e }` single-expression block (if-expr).
pub fn one_expr_block(p: &mut P) -> Result<Json, String> {
    p.nl();
    if !p.at_p(b'{') {
        return Err(juv_rt::terr!("`{{` expected in if-expression", "`{{` attendu dans if-expression"));
    }
    p.i += 1;
    p.semi();
    let e = super::rce::expr(p)?;
    p.semi();
    if !p.at_p(b'}') {
        return Err(juv_rt::terr!("if-expression: single-expression body (v0)", "if-expression : corps à une seule expression (v0)"));
    }
    p.i += 1;
    Ok(e)
}

pub fn else_expr_block(p: &mut P) -> Result<Json, String> {
    p.nl();
    if !p.kw("else") {
        return Err(juv_rt::terr!("if-expression without `else` (v0)", "if-expression sans `else` (v0)"));
    }
    p.i += 1;
    p.nl();
    if p.kw("if") {
        p.i += 1;
        return if_expr(p);
    }
    one_expr_block(p)
}

