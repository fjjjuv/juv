//! `block`/`stmt`/`ident` du parseur R (T3) — extraits `rrp`.
//! Corps : `{…}` (multi) ou statement unique (`if (c) x <- 1`).

use super::jsj::obj;
use super::jsl::T;
use super::rrp::P;
use juv_eval::json_parse::Json;

/// `{…}` → stmts (consumes the braces); else ONE stmt.
/// The `bool` = the body was braced (allows
/// post-newline `else`/`and` in `if_`).
pub fn body(p: &mut P) -> Result<(Vec<Json>, bool), String> {
    p.nl();
    if p.at_p(b'{') {
        p.i += 1;
        let b = block(p)?;
        p.p(b'}')?;
        Ok((b, true))
    } else {
        Ok((stmt(p)?, false))
    }
}

/// Stmts until `}`/`Eof` (not consumed).
pub fn block(p: &mut P) -> Result<Vec<Json>, String> {
    let mut body = vec![];
    loop {
        p.semi();
        if p.at_end() {
            return Ok(body);
        }
        body.extend(stmt(p)?);
    }
}

/// Un statement → 0..n stmts Json.
pub fn stmt(p: &mut P) -> Result<Vec<Json>, String> {
    p.semi();
    type F = fn(&mut P) -> Result<Vec<Json>, String>;
    for (k, f) in [
        ("if", super::rrps::if_ as F),
        ("while", super::rrps::while_),
        ("for", super::rrps::for_),
        ("repeat", super::rrps::repeat_),
    ] {
        if p.kw(k) {
            p.i += 1;
            return f(p);
        }
    }
    if p.kw("return") {
        p.i += 1;
        p.nl();
        if p.at_end() || p.at_op(";") {
            return Ok(vec![obj("Return", &[("v", Json::Null)])]);
        }
        // `return(x)` or `return x` — `(` is swallowed by expr.
        let v = super::rrpe::expr(p, 0)?;
        return Ok(vec![obj("Return", &[("v", v)])]);
    }
    if p.kw("break") || p.kw("next") {
        let t = if p.kw("break") { "Break" } else { "Continue" };
        p.i += 1;
        return Ok(vec![obj(t, &[])]);
    }
    // `library`/`require`/`source`/`attach`/`options` — ignorés.
    if ["library", "require", "source", "attach", "detach", "options",
        "setwd", "par", "rm", "gc"]
        .iter()
        .any(|k| p.kw(k))
    {
        while !p.at_end() && !p.at_op(";") && !matches!(p.peek(), T::Nl) {
            p.i += 1;
        }
        return Ok(vec![]);
    }
    if p.at_end() {
        return Err(format!("`{:?}` inattendu", p.peek()));
    }
    super::rrpe::stmt(p)
}

/// `Id` expected (function/variable/`$` field name).
pub fn ident(p: &mut P) -> Result<String, String> {
    match p.bump() {
        T::Id(s) => Ok(s),
        T::Str(s) => Ok(s), // `x$"a b"` toléré
        t => Err(juv_rt::terr!("ident expected, got {t:?}", "ident attendu, vu {t:?}")),
    }
}
