//! JS IIFE: `let x = (function(…){B})(a)` → `def _I_x` + call;
//! nue `(function(){B})(a);` en statement → `def _iifeN`.

use super::jse::expr;
use super::jsobj::fnm;
use super::jsj::{assign, call, name, obj, P};
use super::jsl::T;
use juv_eval::json_parse::Json;

/// `(function(…){B})(args)` IIFE → `def _I_<nm>` + `nm = _I_<nm>(a)`
/// — `p` on `(` before `function`; `None` if unrecognized shape.
pub fn iife(p: &mut P, nm: &str) -> Result<Option<Vec<Json>>, String> {
    p.open(b'(')?;
    if !p.kw("function") {
        return Ok(None);
    }
    p.i += 1;
    if p.at_op("*") { p.i += 1; }
    if matches!(p.peek(), T::Id(_)) { p.i += 1; } // nom interne
    let (args, defs, star) = super::jsp2::params(p)?;
    p.nl();
    let body = super::jsp::suite(p)?;
    p.close(b')')?;
    if !p.at_p(b'(') {
        return Err(juv_rt::terr!("`(...)`: IIFE call expected", "`(...)` : appel IIFE attendu"));
    }
    let fn_ = format!("_I_{nm}");
    let mut call_args = vec![];
    p.open(b'(')?;
    while !p.at_p(b')') {
        p.nl();
        call_args.push(expr(p)?);
        p.nl();
        if !p.at_op(",") {
            break;
        }
        p.i += 1;
    }
    p.close(b')')?;
    Ok(Some(vec![
        fnm(&fn_, args, defs, star, body),
        assign(name(nm), call(name(&fn_), call_args)),
    ]))
}

/// `(function(){B})(a)` nu en statement → `def _iifeN` + `ExprStmt`
/// (call alone). Try on a clone, commit if recognized.
pub fn iife_stmt(p: &mut P) -> Result<Option<Vec<Json>>, String> {
    if !(p.at_p(b'(') && matches!(p.at(1), T::Id(f) if f == "function")) {
        return Ok(None);
    }
    let mut q = p.clone();
    let nm = format!("_iife{}", p.oc);
    let Some(v) = iife(&mut q, &nm)? else { return Ok(None) };
    let c = super::pyexpr::get(&v[1], "v").cloned().unwrap_or(Json::Null);
    *p = q;
    p.oc += 1;
    Ok(Some(vec![v[0].clone(), obj("ExprStmt", &[("v", c)])]))
}
