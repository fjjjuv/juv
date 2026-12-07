//! Statements JS → Json AST-Python — `jsp::file(src)` consommé par
//! `stmt::stmts` (même émetteur X1/Python). ASI simplifié ; `Nl`
//! internes à `([{` invisibles (`P::open/close`). Dispatch ici ;
//! déclarations `jspd`, fns/classes `jsp2`, contrôle `jsp3`, try
//! `jsp4`, switch `jsp5`, labels `jslbl`/`jscnt`.

use super::jse::expr;
use super::jsj::{aug, jn, obj, P};
use super::jsl::{lex, T};
use juv_eval::json_parse::Json;

pub fn file(src: &str) -> Result<Json, String> {
    let t = lex(src)?;
    let mut p = P { t, i: 0, dp: 0, saw_nl: false, oc: 0, im: vec![], gens: vec![] };
    let mut body = vec![];
    loop {
        semi(&mut p);
        if matches!(p.peek(), T::Eof) {
            break;
        }
        body.extend(stmt(&mut p)?);
        boundary(&mut p)?;
    }
    // `continue` dans un case de switch → `raise _Lc_JCnt()` : chaque
    // vraie boucle enrobée `try … except _Lc_JCnt: pass` (itération
    // suivante). Classe émise en tête si utilisée.
    let mut body = body;
    if super::jscnt::wrap_loops(&mut body) {
        body.insert(0, super::jscnt::jcnt_class());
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
            // `yield* e` → YieldFrom.
            let t = if p.at_op("*") { p.i += 1; "YieldFrom" } else { "Yield" };
            let v = obj(t, &[("v", expr(p)?)]);
            Ok(vec![obj("ExprStmt", &[("v", v)])])
        }
        _ if p.kw("class") => super::jsp2::class(p),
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
        // `{ stmts }` nu = bloc JS (portée `let`/`const` aplatie —
        // `var`-like ; requis par `lbl: {…}` et les blocs libres).
        _ if p.at_p(b'{') => suite(p),
        _ if p.kw("break") || p.kw("continue") => {
            let cont = p.kw("continue");
            p.i += 1;
            // `break lbl`/`continue lbl` → raise sentinelle (jslbl) ;
            // ASI : un `Nl` avant l'ident = pas de label.
            if let T::Id(lbl) = p.peek() {
                let s = super::jslbl::raise(&lbl.clone(), cont);
                p.i += 1;
                return Ok(vec![s]);
            }
            let t = if cont { "Continue" } else { "Break" };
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
        _ if p.kw("debugger") => { p.i += 1; Ok(vec![]) }
        _ if p.kw("delete") => super::jsp5::del_stmt(p),
        _ if p.at_op("++") || p.at_op("--") => {
            let py = if p.at_op("++") { "Add" } else { "Sub" };
            p.i += 1;
            Ok(vec![aug(expr(p)?, py, obj("Const", &[("v", jn(1.0))]))])
        }
        _ => {
            // IIFE `(function(){B})(a)` / `x={m(){…}}` → `jsobj`.
            if let Some(ss) = super::jsobj::iife_stmt(p)? {
                return Ok(ss);
            }
            if let Some(v) = super::jsobj::assign_obj(p)? {
                return Ok(v);
            }
            let e = expr(p)?;
            // `lbl:` — label (sentinelles `jslbl`).
            if p.at_op(":") {
                return super::jslbl::named(p, &e);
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
