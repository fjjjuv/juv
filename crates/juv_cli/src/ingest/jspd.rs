//! Déclarations JS (`jsp`) : `let|const|var x = e`, `let [a,b] =
//! l`, `let {k, j: n} = o` (déstructuration), virgules multiples ;
//! `let f = (a)=>{…}` → `Fn`, `let f = (a)=>e` → `Lambda`.

use super::jse::expr;
use super::jsj::{assign, js, name, obj, P};
use super::jsl::T;
use juv_eval::json_parse::Json;

/// Une ou plusieurs déclarations séparées par des virgules.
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
                    out.push(rhs_named(p, &n)?);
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
            t => return Err(format!("cible de déclaration attendue, vu {t:?}")),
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
            let T::Id(n) = p.bump() else { return Err("ident attendu".into()) };
            elts.push(obj("Star", &[("v", name(&n))]));
        } else if p.at_op(",") {
            elts.push(name("_"));
        } else {
            let T::Id(n) = p.bump() else { return Err("ident attendu".into()) };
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

/// `x = <flèche|expr>` en position `let` : flèche à bloc → `Fn` ;
/// flèche expression → `Lambda` ; `let f = function…`/`class…`
/// → `def`/`class` nommés ; sinon expression ordinaire.
fn rhs_named(p: &mut P, nm: &str) -> Result<Json, String> {
    if p.kw("function") {
        p.i += 1;
        if p.at_op("*") { p.i += 1; }
        if matches!(p.peek(), T::Id(_)) { p.i += 1; } // nom interne
        let (args, defs, star) = super::jsp2::params(p)?;
        p.nl();
        return super::jsp2::fn_named(nm, args, defs, star, p);
    }
    if p.kw("class") {
        p.i += 1;
        if matches!(p.peek(), T::Id(_)) { p.i += 1; } // nom interne
        p.nl();
        return super::jsp2::class_body(p, nm);
    }
    if p.at_p(b'(') {
        if let Some((args, defs, star, ni)) = super::jse5::arrow_params(p) {
            p.i = ni;
            p.nl();
            if p.at_p(b'{') {
                return super::jsp2::fn_named(nm, args, defs, star, p);
            }
            if !defs.is_empty() || star.is_some() {
                return Err("défauts/rest en lambda v0 — 'let f = (…)=>{}'".into());
            }
            let v = expr(p)?;
            return Ok(assign(
                name(nm),
                obj("Lambda", &[("args", Json::Arr(
                    args.iter().map(|a| js(a)).collect())), ("v", v)]),
            ));
        }
    }
    if let T::Id(x) = p.peek().clone() {
        if matches!(p.at(1), T::Op("=>")) {
            p.i += 2;
            p.nl();
            if p.at_p(b'{') {
                return super::jsp2::fn_named(nm, vec![x], vec![], None, p);
            }
            return Ok(assign(
                name(nm),
                obj("Lambda", &[("args", Json::Arr(vec![js(&x)])), ("v", expr(p)?)]),
            ));
        }
    }
    Ok(assign(name(nm), expr(p)?))
}
