//! Statements JS → Json AST-Python — `jsp::file(src)` =
//! `{"t":"Module","body":[…]}` consommé par `stmt::stmts` (le même
//! émetteur que X1/Python). ASI simplifié : un statement finit par
//! `;`, une fin de ligne, `}` ou EOF — les `Nl` internes à `([{`
//! sont invisibles (`P::open/close`). Dispatch ici ; déclarations
//! `jspd`, fonctions/classes `jsp2`, contrôle `jsp3`, try `jsp4`.

use super::jse::expr;
use super::jsj::{assign, aug, jn, obj, P};
use super::jsl::{lex, T};
use juv_eval::json_parse::Json;

pub fn file(src: &str) -> Result<Json, String> {
    let t = lex(src)?;
    let mut p = P { t, i: 0, dp: 0, saw_nl: false, oc: 0, im: vec![] };
    let mut body = vec![];
    loop {
        semi(&mut p);
        if matches!(p.peek(), T::Eof) {
            break;
        }
        body.extend(stmt(&mut p)?);
        boundary(&mut p)?;
    }
    Ok(obj("Module", &[("body", Json::Arr(body))]))
}

/// `{…}` → stmts internes ; statement seul → vec d'un coup.
pub(super) fn suite(p: &mut P) -> Result<Vec<Json>, String> {
    p.nl();
    if p.at_p(b'{') {
        p.i += 1;
        let mut v = vec![];
        loop {
            semi(p);
            if p.at_p(b'}') {
                p.i += 1;
                return Ok(v);
            }
            if matches!(p.peek(), T::Eof) {
                return Err("'}' manquant".into());
            }
            v.extend(stmt(p)?);
            boundary(p)?;
        }
    }
    stmt(p)
}

/// `Nl`/`;` vides entre statements.
use super::jsj2::{boundary, semi};


pub(super) fn stmt(p: &mut P) -> Result<Vec<Json>, String> {
    match () {
        _ if p.kw("let") || p.kw("const") || p.kw("var") => {
            p.i += 1;
            super::jspd::decl(p)
        }
        _ if p.kw("function") => Ok(vec![super::jsp2::func(p, None)?]),
        _ if p.kw("async") => {
            p.i += 1;
            if p.kw("function") {
                Ok(vec![super::jsp2::func(p, None)?])
            } else {
                Err("async hors function v0".into())
            }
        }
        _ if p.kw("yield") => {
            p.i += 1;
            p.nl();
            let v = if p.at_op("*") {
                p.i += 1; // `yield* e` → YieldFrom (→ for/yield)
                obj("YieldFrom", &[("v", expr(p)?)])
            } else {
                obj("Yield", &[("v", expr(p)?)])
            };
            Ok(vec![obj("ExprStmt", &[("v", v)])])
        }
        _ if p.kw("class") => Ok(vec![super::jsp2::class(p)?]),
        _ if p.kw("if") => Ok(vec![super::jsp3::if_(p)?]),
        _ if p.kw("while") => Ok(vec![super::jsp3::while_(p)?]),
        _ if p.kw("do") => Ok(vec![super::jsp3::dowhile(p)?]),
        _ if p.kw("for") => super::jsp3::for_(p),
        _ if p.kw("return") => {
            p.i += 1;
            let bare =
                matches!(p.peek(), T::Nl | T::Eof | T::P(b'}')) || p.at_op(";");
            let v = if bare { Json::Null } else { expr(p)? };
            Ok(vec![obj("Return", &[("v", v)])])
        }
        _ if p.kw("break") || p.kw("continue") => {
            let t = if p.kw("break") { "Break" } else { "Continue" };
            p.i += 1;
            Ok(vec![obj(t, &[])])
        }
        _ if p.kw("throw") => {
            p.i += 1;
            Ok(vec![obj("Raise", &[("v", expr(p)?)])])
        }
        _ if p.kw("try") => Ok(vec![super::jsp4::try_(p)?]),
        _ if p.kw("switch") => Ok(vec![super::jsp5::switch_(p)?]),
        _ if p.kw("import") => Ok(vec![super::jspi::import_(p)?]),
        _ if p.kw("export") => super::jspi::export_(p),
        _ if p.kw("debugger") => {
            p.i += 1;
            Ok(vec![])
        }
        _ if p.kw("delete") => {
            p.i += 1;
            // `delete o.k` → `del(o,"k")` via `jse3::delete_of` ;
            // `delete a[0]` (index littéral) → `a[0] = none`
            // (trou JS — longueur préservée, `del` décalerait).
            let t = expr(p)?;
            let s = super::pyexpr::get(&t, "s").cloned().unwrap_or(Json::Null);
            let hole = super::pyexpr::tag(&t) == "Sub"
                && super::pyexpr::tag(&s) == "Const"
                && matches!(super::pyexpr::get(&s, "v"), Some(Json::Num(_)));
            if hole {
                let n = obj("Const", &[("v", Json::Null)]);
                Ok(vec![assign(t, n)])
            } else {
                let v = super::jse3::delete_of(t)?;
                Ok(vec![obj("ExprStmt", &[("v", v)])])
            }
        }
        _ if p.at_op("++") || p.at_op("--") => {
            let py = if p.at_op("++") { "Add" } else { "Sub" };
            p.i += 1;
            Ok(vec![aug(expr(p)?, py, obj("Const", &[("v", jn(1.0))]))])
        }
        _ => {
            let e = expr(p)?;
            if p.at_op(":") {
                return Err("labels non supportés v0".into());
            }
            if let Some(t) = p.tail_of(e.clone())? {
                return Ok(vec![t]);
            }
            match super::jspf2::for_each(&e)? {
                Some(f) => Ok(vec![f]),
                None => Ok(vec![obj("ExprStmt", &[("v", e)])]),
            }
        }
    }
}


