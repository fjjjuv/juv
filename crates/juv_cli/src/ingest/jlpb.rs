//! `block`/`stmt`/`ident` du parseur Julia (T3) — extraits de
//! `jlp` (≤150).

use super::jlp::P;
use super::jsl::T;
use juv_eval::json_parse::Json;

/// Stmts until a closing keyword (not consumed).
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
    use super::jsj::obj;
    type F = fn(&mut P) -> Result<Vec<Json>, String>;
    p.semi();
    for (k, f) in [
        ("function", super::jlps3::func as F),
        ("if", super::jlps::if_),
        ("while", super::jlps2::while_),
        ("for", super::jlps2::for_),
        ("let", super::jlps2::let_),
        ("try", super::jlps2::try_),
        ("struct", super::jlps4::struct_),
        ("begin", |p: &mut P| Ok(block(p)?)),
    ] {
        if p.kw(k) {
            p.i += 1;
            return f(p);
        }
    }
    if p.kw("mutable") {
        p.i += 1;
        if p.kw("struct") {
            p.i += 1;
            return super::jlps4::struct_(p);
        }
        return Err(juv_rt::terr!("`mutable` outside struct", "`mutable` hors struct"));
    }
    if p.kw("return") {
        p.i += 1;
        if p.at_end() || p.at_op(";") {
            return Ok(vec![obj("Return", &[("v", Json::Null)])]);
        }
        let v = super::jlpe::expr(p, 0)?;
        return Ok(vec![obj("Return", &[("v", v)])]);
    }
    if p.kw("break") || p.kw("continue") {
        let t = if p.kw("break") { "Break" } else { "Continue" };
        p.i += 1;
        return Ok(vec![obj(t, &[])]);
    }
    if ["local", "global", "const"].iter().any(|k| p.kw(k)) {
        p.i += 1; // annotation de portée → assign ordinaire
    }
    if ["macro", "module", "baremodule", "export", "using", "import"]
        .iter()
        .any(|k| p.kw(k))
    {
        while !p.at_end() && !p.at_op(";") && !matches!(p.peek(), T::Nl) {
            p.i += 1;
        }
        return Ok(vec![]);
    }
    if p.kw("end") || matches!(p.peek(), T::Eof) {
        return Err("`end` inattendu".into());
    }
    super::jlpe7::stmt(p).map(|s| vec![s])
}

/// `Id` expected (function/variable name).
pub fn ident(p: &mut P) -> Result<String, String> {
    match p.bump() {
        T::Id(s) => Ok(s),
        t => Err(juv_rt::terr!("ident expected, got {t:?}", "ident attendu, vu {t:?}")),
    }
}
