//! Contrôle Rust : `if`/`else if`/`else`, `while`, `loop`→
//! `While(true)`, `for pat in it` → `For` (déstructuration
//! `(a,b)` → `a=_t[0]` en tête de corps). `let`-patterns
//! (`if let`/`while let`) refusés en v0.

use super::jsj::{name, obj};
use super::rc::P;
use juv_eval::json_parse::Json;

/// `if c {B} else …` — cond sans parens obligatoire.
pub fn if_(p: &mut P) -> Result<Vec<Json>, String> {
    p.i += 1; // `if`
    if p.kw("let") {
        return Err("`if let` non supporté (v0)".into());
    }
    p.nosl += 1;
    let c = super::rce::expr(p)?;
    p.nosl -= 1;
    let b = super::rcs::braces(p)?;
    let mut ore = vec![];
    p.nl();
    if p.kw("else") {
        p.i += 1;
        p.nl();
        ore = if p.kw("if") {
            if_(p)?
        } else {
            super::rcs::braces(p)?
        };
    }
    Ok(vec![obj("If", &[("test", c), ("body", Json::Arr(b)),
        ("ore", Json::Arr(ore))])])
}

/// `while c {B}` → `While` ; `while let` refusé.
pub fn while_(p: &mut P) -> Result<Vec<Json>, String> {
    p.i += 1;
    if p.kw("let") {
        return Err("`while let` non supporté (v0)".into());
    }
    p.nosl += 1;
    let c = super::rce::expr(p)?;
    p.nosl -= 1;
    let b = super::rcs::braces(p)?;
    Ok(vec![obj("While", &[("test", c), ("body", Json::Arr(b))])])
}

/// `loop {B}` → `While(true)`.
pub fn loop_(p: &mut P) -> Result<Vec<Json>, String> {
    p.i += 1;
    let b = super::rcs::braces(p)?;
    Ok(vec![obj("While", &[
        ("test", obj("Const", &[("v", Json::Bool(true))])),
        ("body", Json::Arr(b)),
    ])])
}

/// `for pat in it {B}` → `For`. `pat` : nom, `_`, `(a,b…)`
/// (déstructuré via `_t` temporaire).
pub fn for_(p: &mut P) -> Result<Vec<Json>, String> {
    p.i += 1;
    p.nl();
    let (tg, pre) = for_pat(p)?;
    if !p.kw("in") {
        return Err(format!("`in` attendu dans `for`, vu {:?}", p.peek()));
    }
    p.i += 1;
    p.nosl += 1;
    let it = super::rce::expr(p)?;
    p.nosl -= 1;
    let mut b = super::rcs::braces(p)?;
    b.splice(0..0, pre);
    Ok(vec![obj("For", &[("tg", tg), ("it", it),
        ("body", Json::Arr(b)), ("ore", Json::Arr(vec![]))])])
}

/// Pattern de `for` : `x`, `mut x`, `_`, `(a, b)` → tg + stmts
/// de déstructuration à insérer en tête de corps.
fn for_pat(p: &mut P) -> Result<(Json, Vec<Json>), String> {
    p.nl();
    for k in ["mut", "ref", "move"] {
        if p.kw(k) {
            p.i += 1;
            p.nl();
        }
    }
    if let super::jsl::T::Id(n) = p.peek().clone() {
        if !n.starts_with('\'') {
            p.i += 1;
            return Ok((name(&n), vec![]));
        }
    }
    if p.at_p(b'(') {
        let t = p.fresh();
        p.i += 1;
        let mut ns = vec![];
        while !p.at_p(b')') {
            p.nl();
            if let super::jsl::T::Id(n) = p.bump() {
                ns.push(n);
            } else {
                return Err("pattern tuple : ident attendu".into());
            }
            p.nl();
            if p.at_op(",") {
                p.i += 1;
            } else {
                break;
            }
        }
        p.p(b')')?;
        let pre: Vec<Json> = ns
            .iter()
            .enumerate()
            .map(|(k, n)| {
                super::jsj::assign(
                    name(n),
                    obj("Sub", &[("v", name(&t)),
                        ("s", super::rlx::jnc(k as f64))]),
                )
            })
            .collect();
        return Ok((name(&t), pre));
    }
    Err(format!("pattern `for` non supporté : {:?}", p.peek()))
}
