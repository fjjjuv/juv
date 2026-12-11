//! `defmodule`/`defstruct`/directives/`raise` (extraits
//! `elps`, ≤150) — module→corps aplati (`p.mods`),
//! `defstruct`→`Class` init, `import`/`alias`/`use`/`quote`
//! sautés, `raise`/`throw`→`rpanic`.

use super::jsj::*;
use super::jsl::T;
use super::elp::P;
use juv_eval::json_parse::Json;

/// `defmodule M do body end` → body at top level; inner
/// `def`s get named `M_f`? v0: RAW names
/// (flatten — `M.f` → `f` via `route` just in case).
pub fn module_(p: &mut P) -> Result<Vec<Json>, String> {
    p.nl();
    let mut n = super::elpb::ident(p)?;
    while p.at_op(".") {
        p.i += 1;
        n = format!("{n}.{}", super::elpb::ident(p)?);
    }
    p.mods.push(n);
    // `do` or attributes before `do`.
    let mut b = super::elpb::do_block(p)?;
    p.nl();
    if p.kw("end") {
        p.i += 1;
    }
    Ok(std::mem::take(&mut b))
}

/// `defstruct [champs]` → `Class` + `init` (champs → `self.f`).
pub fn defstruct_(p: &mut P) -> Result<Vec<Json>, String> {
    p.nl();
    let mut fields = vec![];
    if p.at_p(b'[') {
        p.i += 1;
        while !p.at_p(b']') {
            p.nl();
            if let T::Id(k) = p.peek().clone() {
                p.i += 1;
                if p.at_op(":") {
                    p.i += 1;
                    super::elpe::expr(p, 0)?; // défaut — v0 effacé
                }
                fields.push(k);
            } else {
                p.i += 1;
            }
            p.nl();
            if !p.at_op(",") {
                break;
            }
            p.i += 1;
            p.nl();
        }
        p.p(b']')?;
    }
    let mut es = vec![];
    for f in &fields {
        es.push(obj("ExprStmt", &[("v", call(name("jset"),
            vec![name("self"), obj("Const", &[("v",
                Json::Str(f.clone()))]), name(f)]))]));
    }
    Ok(vec![obj("Class", &[
        ("name", js("_s")),
        ("body", Json::Arr(vec![super::elps::fn_node("init",
            fields.iter().map(|f| js(f)).collect(),
            vec![], es)])),
    ])])
}

/// Skips the whole line (no-op directive in v0).
pub fn skip_stmt(p: &mut P) -> Result<Vec<Json>, String> {
    while !p.at_end()
        && !p.at_op(";")
        && !matches!(p.peek(), T::Nl)
    {
        p.i += 1;
    }
    Ok(vec![])
}

/// `quote`/`defprotocol`/`defimpl` — skips the whole `do…end`.
pub fn skip_block(p: &mut P) -> Result<Vec<Json>, String> {
    let mut depth = 0;
    while !matches!(p.peek(), T::Eof) {
        if (p.kw("do") || p.kw("fn"))
            && !matches!(p.at(1), T::Op(":"))
        {
            depth += 1;
        } else if p.kw("end") {
            depth -= 1;
            if depth <= 0 {
                p.i += 1;
                return Ok(vec![]);
            }
        } else if depth == 0 && p.at_end() {
            return Ok(vec![]);
        }
        p.i += 1;
    }
    Ok(vec![])
}

/// `raise(msg)` / `throw(v)` → `rpanic`.
pub fn raise_(p: &mut P) -> Result<Vec<Json>, String> {
    let v = super::elpe::expr(p, 0)?;
    Ok(vec![obj("ExprStmt",
        &[("v", call(name("rpanic"), vec![v]))])])
}
/// `throw v` — same treatment (v0: `catch`/`rescue` not
/// liés → `rpanic` aussi).
pub fn throw_(p: &mut P) -> Result<Vec<Json>, String> {
    raise_(p)
}
