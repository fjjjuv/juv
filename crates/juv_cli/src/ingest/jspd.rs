//! Déclarations JS (`jsp`) : `let|const|var x = e`, `let [a,b] =
//! l`, `let {k, j: n} = o` (déstructuration), virgules multiples ;
//! `let f = (a)=>{…}` → `Fn`, `let f = (a)=>e` → `Lambda`.

use super::jse::expr;
use super::jsj::{assign, js, name, obj, P};
use super::jsl::T;
use juv_eval::json_parse::Json;

/// One or more comma-separated declarations.
pub fn decl(p: &mut P) -> Result<Vec<Json>, String> {
    let mut out = vec![];
    loop {
        p.nl();
        match p.peek().clone() {
            T::Id(n) => {
                p.i += 1;
                p.nl();
                if p.at_op("=") {
                    p.i += 1;
                    p.nl();
                    out.extend(rhs_named(p, &n)?);
                } else {
                    out.push(assign(name(&n), obj("Const", &[("v", Json::Null)])));
                }
            }
            T::P(b'[') => {
                let tg = pattern_list(p)?;
                p.nl();
                p.op("=")?;
                p.nl();
                out.push(assign(tg, expr(p)?));
            }
            T::P(b'{') => {
                let bs = super::jspd2::pattern_obj(p)?;
                p.nl();
                p.op("=")?;
                p.nl();
                let v = expr(p)?;
                out.extend(super::jspd2::expand_obj(v, &bs));
            }
            t => return Err(juv_rt::terr!("declaration target expected, got {t:?}", "cible de déclaration attendue, vu {t:?}")),
        }
        p.nl();
        if !p.at_op(",") {
            return Ok(out);
        }
        p.i += 1;
    }
}

/// `[a, , b, ...r]` → List de names (trou → `_`, +Star).
pub(super) fn pattern_list(p: &mut P) -> Result<Json, String> {
    p.open(b'[')?;
    let mut elts = vec![];
    while !p.at_p(b']') {
        if p.at_op("...") {
            p.i += 1;
            let T::Id(n) = p.bump() else { return Err(juv_rt::terr!("ident expected", "ident attendu")) };
            elts.push(obj("Star", &[("v", name(&n))]));
        } else if p.at_op(",") {
            elts.push(name("_"));
        } else {
            let T::Id(n) = p.bump() else { return Err(juv_rt::terr!("ident expected", "ident attendu")) };
            elts.push(name(&n));
        }
        if !p.at_op(",") {
            break;
        }
        p.i += 1;
        p.nl();
    }
    p.close(b']')?;
    Ok(obj("List", &[("elts", Json::Arr(elts))]))
}

/// `x = <arrow|expr>` in `let` position: block arrow → `Fn`;
/// expression arrow → `Lambda`; `let f = function…`/`class…`
/// → named `def`/`class`; else ordinary expression.
fn rhs_named(p: &mut P, nm: &str) -> Result<Vec<Json>, String> {
    if p.kw("function") {
        p.i += 1;
        if p.at_op("*") { p.i += 1; }
        if matches!(p.peek(), T::Id(_)) { p.i += 1; } // nom interne
        let (args, defs, star) = super::jsp2::params(p)?;
        p.nl();
        return Ok(vec![super::jsp2::fn_named(nm, args, defs, star, p)?]);
    }
    if p.kw("class") {
        p.i += 1;
        if matches!(p.peek(), T::Id(_)) { p.i += 1; } // nom interne
        p.nl();
        let mut post = vec![];
        let c = super::jsp2::class_body(p, nm, &mut post)?;
        post.insert(0, c);
        return Ok(post);
    }
    // `let o = {x:5, m(){…}}` → `_O_o` class (jsobj) — try on
    // a clone (no method → ordinary Dict literal).
    if p.at_p(b'{') {
        let mut q = p.clone();
        if let Some(ss) = super::jsobj::objcls(&mut q, nm)? {
            *p = q;
            return Ok(ss);
        }
    }
    if p.at_p(b'(') {
        // `let x = (function(){…})(a)` IIFE → `def _I_x` + call.
        if matches!(p.at(1), T::Id(f) if f == "function") {
            let mut q = p.clone();
            if let Some(ss) = super::jsobj::iife(&mut q, nm)? {
                *p = q;
                return Ok(ss);
            }
        }
        if let Some((args, defs, star, ni)) = super::jse5::arrow_params(p) {
            p.i = ni;
            p.nl();
            if p.at_p(b'{') {
                return Ok(vec![super::jsp2::fn_named(nm, args, defs, star, p)?]);
            }
            if !defs.is_empty() || star.is_some() {
                return Err(juv_rt::terr!("defaults/rest in lambda v0 — 'let f = (…)=>{{}}'", "défauts/rest en lambda v0 — 'let f = (…)=>{{}}'"));
            }
            let v = expr(p)?;
            return Ok(vec![assign(
                name(nm),
                obj("Lambda", &[("args", Json::Arr(
                    args.iter().map(|a| js(a)).collect())), ("v", v)]),
            )]);
        }
    }
    if let T::Id(x) = p.peek().clone() {
        if matches!(p.at(1), T::Op("=>")) {
            p.i += 2;
            p.nl();
            if p.at_p(b'{') {
                return Ok(vec![
                    super::jsp2::fn_named(nm, vec![x], vec![], None, p)?]);
            }
            return Ok(vec![assign(
                name(nm),
                obj("Lambda", &[("args", Json::Arr(vec![js(&x)])), ("v", expr(p)?)]),
            )]);
        }
    }
    Ok(vec![assign(name(nm), expr(p)?)])
}
