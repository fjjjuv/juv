//! Déclarations : `skip_ty` (types effacés : `&T` `*` `<…>`
//! `[T;n]` `(A,B)` `A::B` `dyn`/`impl`/`fn`, bornes `+`), `fn`
//! (génériques, `self`-variantes → `self`, `-> R`, `where`) ;
//! `;` prototype → ignoré.

use super::jsj::obj;
use super::jsl::T;
use super::rc::P;
use juv_eval::json_parse::Json;

/// `fn f<…>(a: T, &self, mut b: U…) -> R [where …] {B} ;` → `Fn`.
pub fn func(p: &mut P) -> Result<Vec<Json>, String> {
    p.i += 1; // `fn`
    let T::Id(nm) = p.bump() else {
        return Err(juv_rt::terr!("function name expected", "nom de fonction attendu"));
    };
    p.nl();
    if p.at_op("<") {
        super::rct::skip_gen(p)?;
    }
    p.p(b'(')?;
    let mut args = vec![];
    while !p.at_p(b')') {
        p.nl();
        param(p, &mut args)?;
        p.nl();
        if p.at_op(",") {
            p.i += 1;
        } else {
            break;
        }
    }
    p.p(b')')?;
    p.nl();
    if p.at_op("->") {
        p.i += 1;
        super::rct::skip_ty(p)?;
    }
    if p.kw("where") {
        while !p.at_p(b'{') && !p.at_op(";") {
            p.i += 1;
        }
    }
    p.nl();
    if p.at_op(";") {
        p.i += 1;
        return Ok(vec![]); // prototype (extern ffi)
    }
    let mut b = super::rcs::braces(p)?;
    // Rust: the body's last expression is the return value.
    if let Some(last) = b.last_mut() {
        tailify(last);
    }
    if nm == "main" && p.imps.is_empty() {
        p.has_main = true;
    }
    Ok(vec![super::lpf::fn_obj(&nm, args, None, b)])
}

/// One param: `self` variants → `self`; `[mut|ref] name [: T]`.
fn param(p: &mut P, args: &mut Vec<String>) -> Result<(), String> {
    for k in ["&", "&&", "mut", "ref"] {
        while p.at_op(k) || p.kw(k) {
            p.i += 1;
            p.nl();
        }
    }
    match p.peek().clone() {
        T::Id(n) if n == "self" || n == "Self" => {
            p.i += 1;
            args.push("self".into());
        }
        T::Id(n) if n == "_" => {
            p.i += 1;
            args.push(format!("_{}", p.tmp));
        }
        T::Id(n) if !n.starts_with('\'') => {
            p.i += 1;
            args.push(n);
        }
        t => return Err(juv_rt::terr!("parameter expected, got {t:?}", "paramètre attendu, vu {t:?}")),
    }
    p.nl();
    if p.at_op(":") {
        p.i += 1;
        super::rct::skip_ty(p)?;
    }
    Ok(())
}

/// Last expr of a body → `Return` (recursive in `If`/`ore` —
/// a terminal `if`/`match` is the Rust return value).
fn tailify(s: &mut Json) {
    let pe = super::pyexpr::get;
    match super::pyexpr::tag(s) {
        "ExprStmt" => {
            let v = pe(s, "v").cloned().unwrap_or(Json::Null);
            *s = obj("Return", &[("v", v)]);
        }
        "If" => {
            let (t, mut b, mut o) = (
                pe(s, "test").cloned().unwrap_or(Json::Null),
                pe(s, "body").cloned().unwrap_or(Json::Arr(vec![])),
                pe(s, "ore").cloned().unwrap_or(Json::Arr(vec![])),
            );
            for arr in [&mut b, &mut o] {
                if let Json::Arr(v) = arr {
                    if let Some(l) = v.last_mut() {
                        tailify(l);
                    }
                }
            }
            *s = obj("If", &[("test", t), ("body", b), ("ore", o)]);
        }
        _ => {}
    }
}
