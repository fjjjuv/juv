//! Statements JS → Json AST-Python — `jsp::file(src,dir)`
//! consumed by `stmt::stmts`. `jspd` declarations, `jsp2` fns/
//! classes, `jsp3` control, `jsp4` try, `jsp5` switch, `jslbl`/
//! `jscnt` labels, `jsex` `export *`.

use super::jse::expr;
use super::jsj::{aug, jn, obj, P};
use super::jsl::{lex, T};
use juv_eval::json_parse::Json;

pub fn file(src: &str, dir: &std::path::Path) -> Result<Json, String> {
    parse(src, dir, 0).map(|(j, _)| j)
}

/// Parse + noms exportés — `depth` borne `export *` (jsex).
pub(super) fn parse(
    src: &str,
    dir: &std::path::Path,
    depth: u8,
) -> Result<(Json, Vec<String>), String> {
    let t = lex(src)?;
    let mut p = P { t, i: 0, dp: 0, saw_nl: false, oc: 0, im: vec![],
        gens: vec![], dir: dir.into(), exports: vec![], depth,
        wasync: false, defs: vec![], anon: 0 };
    let mut body = vec![];
    loop {
        semi(&mut p);
        if matches!(p.peek(), T::Eof) {
            break;
        }
        body.extend(stmt(&mut p).map_err(|e| {
            super::jsl::lerr(&p.t, p.i, e)
        })?);
        boundary(&mut p)?;
    }
    // `continue` en case → `raise _Lc_JCnt` : boucles enrobées
    // try/except (jscnt::wrap_loops).
    let mut body = body;
    if super::jscnt::wrap_loops(&mut body) {
        body.insert(0, super::jscnt::jcnt_class());
    }
    // `def _fa{N}` hissées (flèches à bloc) en tête de module.
    p.defs.extend(body);
    let ex = p.exports.clone();
    let body = p.defs;
    Ok((obj("Module", &[("body", Json::Arr(body))]), ex))
}

use super::jsj2::{boundary, semi};
pub(super) use super::jslbl::suite;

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
                Err(juv_rt::terr!("async outside function v0", "async hors function v0"))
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
        // `var`-like; required by `lbl: {…}` and free blocks).
        _ if p.at_p(b'{') => suite(p),
        _ if p.kw("break") || p.kw("continue") => {
            let cont = p.kw("continue");
            p.i += 1;
            // `break lbl`/`continue lbl` → raise sentinelle (jslbl) ;
            // ASI: an `Nl` before the ident = no label.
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
        _ if p.kw("export") => super::jspi2::export_(p),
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
