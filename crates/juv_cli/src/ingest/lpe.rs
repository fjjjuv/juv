//! Expressions Lua → Json : Pratt binaire + unaires
//! `not`/`-`/`#`/`~` ; postfixe `a.b`, `a[k]`, `f(…)`, `o:m(…)`,
//! `f"s"`, `f{…}` ; tables `{…}` (positionnelle → `List`, nommée
//! → `Dict`, mixte → `Dict` clés 1..n). `..` → concat `str`+`+`,
//! `^` → `Pow`, bitwise → builtins (`bor`/`band`/`bxor`/`shl`/`shr`).

mod lpe2;

use super::jsj::{call, jn, js, name, obj};
use super::lp::P;
use juv_eval::json_parse::Json;

pub(super) fn ncall(n: &str, a: Vec<Json>) -> Json {
    call(name(n), a)
}

/// `e, e, …` → list of exprs.
pub(super) fn explist(p: &mut P) -> Result<Vec<Json>, String> {
    let mut v = vec![expr(p, 0)?];
    while p.at_op(",") {
        p.i += 1;
        v.push(expr(p, 0)?);
    }
    Ok(v)
}

/// `e, e, …` → `Json` unique (1) ou `List`.
pub(super) fn explist1(p: &mut P) -> Result<Json, String> {
    let mut v = explist(p)?;
    Ok(if v.len() == 1 { v.pop().unwrap() }
        else { obj("List", &[("elts", Json::Arr(v))]) })
}

pub(super) fn expr(p: &mut P, min: u8) -> Result<Json, String> {
    let mut l = un_atom(p)?;
    loop {
        p.nl();
        let Some((lbp, rbp, k)) = lpe2::bp(p) else { break };
        if lbp < min {
            break;
        }
        p.i += 1;
        l = lpe2::apply(k, l, expr(p, rbp)?);
    }
    Ok(l)
}

/// Unaire `not`/`-`/`#`/`~` ou atome+postfixe.
fn un_atom(p: &mut P) -> Result<Json, String> {
    p.nl();
    if p.kw("not") {
        p.i += 1;
        let v = expr(p, 21)?;
        return Ok(obj("UnOp", &[("op", js("Not")), ("v", v)]));
    }
    if p.at_op("-") {
        p.i += 1;
        let v = expr(p, 21)?;
        return Ok(obj("UnOp", &[("op", js("USub")), ("v", v)]));
    }
    if p.at_op("#") {
        p.i += 1;
        return Ok(ncall("len", vec![expr(p, 21)?]));
    }
    if p.at_op("~") {
        p.i += 1;
        let v = expr(p, 21)?;
        return Ok(ncall("bxor", vec![v, jn(-1.0)]));
    }
    super::lpe3::suffixed(p)
}
