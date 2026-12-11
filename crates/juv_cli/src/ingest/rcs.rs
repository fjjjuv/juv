//! Dispatch stmt + blocs du front Rust. `;` non significatif
//! outside expression — `semi` before each stmt. `let`/`if`/
//! `while`/`loop`/`for`/`match` → rcs2-4 ; items (`fn`/`struct`/
//! `impl`/…) → rcd2 ; exprs → rce3.

use super::jsj::obj;
use super::jsl::T;
use super::rc::P;
use juv_eval::json_parse::Json;

/// Stmts until `}` (consumed) or eof.
pub(super) fn block(p: &mut P) -> Result<Vec<Json>, String> {
    let mut body = vec![];
    loop {
        p.semi();
        if p.at_p(b'}') {
            p.i += 1;
            return Ok(body);
        }
        if matches!(p.peek(), T::Eof) {
            return Err(juv_rt::terr!("unclosed Rust block (`}}` missing)", "bloc Rust non fermé (`}}` manquant)"));
        }
        body.extend(stmt(p)?);
    }
}

/// `{B}` expected (if/while/fn body — mandatory in Rust).
pub(super) fn braces(p: &mut P) -> Result<Vec<Json>, String> {
    p.nl();
    if !p.at_p(b'{') {
        return Err(juv_rt::terr!("`{{` expected, got {:?}", "`{{` attendu, vu {:?}", p.peek()));
    }
    p.i += 1;
    block(p)
}

/// Un statement/item Rust → 0..n stmts Json.
pub fn stmt(p: &mut P) -> Result<Vec<Json>, String> {
    p.semi();
    p.attrs();
    p.semi();
    if p.at_p(b'{') {
        p.i += 1;
        return block(p);
    }
    for (k, f) in [
        ("let", super::rcs4::let_ as fn(&mut P) -> Result<Vec<Json>, String>),
        ("if", super::rcs2::if_),
        ("while", super::rcs2::while_),
        ("loop", super::rcs2::loop_),
        ("for", super::rcs2::for_),
        ("match", super::rcs3::match_),
        ("fn", super::rcd::func),
        ("struct", super::rcd2::struct_),
        ("impl", super::rcd2::impl_),
        ("enum", super::rcd3::enum_),
        ("use", super::rcd3::use_),
        ("mod", super::rcd3::mod_),
        ("trait", super::rcd3::skip_item),
        ("type", super::rcd3::skip_item),
        ("union", super::rcd3::skip_item),
        ("const", super::rcd3::const_),
        ("static", super::rcd3::const_),
        ("pub", super::rcd3::pub_),
        ("extern", super::rcd3::skip_item),
        ("macro_rules", super::rcd3::skip_item),
        ("macro", super::rcd3::skip_item),
    ] {
        if p.kw(k) {
            return f(p);
        }
    }
    if p.kw("return") {
        p.i += 1;
        p.nl();
        let v =
            if p.at_op(";") { Json::Null } else { super::rce::expr(p)? };
        p.semi();
        return Ok(vec![obj("Return", &[("v", v)])]);
    }
    if p.kw("break") || p.kw("continue") {
        let b = p.kw("break");
        p.i += 1;
        p.nl();
        if p.at_lt() {
            return Err(juv_rt::terr!("loop labels `'a` not supported (v0)", "labels de boucle `'a` non supportés (v0)"));
        }
        if b && !p.at_op(";") && !p.at_p(b'}') {
            return Err(juv_rt::terr!("`break value` not supported (v0)", "`break valeur` non supporté (v0)"));
        }
        p.semi();
        return Ok(vec![obj(if b { "Break" } else { "Continue" }, &[])]);
    }
    for k in ["async", "unsafe", "move", "dyn"] {
        if p.kw(k) {
            p.i += 1; // modifier — the next stmt counts
            return stmt(p);
        }
    }
    for k in ["yield", "asm", "become"] {
        if p.kw(k) {
            return Err(juv_rt::terr!("`{k}` not supported (Rust v0)", "`{k}` non supporté (Rust v0)"));
        }
    }
    super::rce6::expr_stmt(p)
}
