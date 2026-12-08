//! Items Elixir (T3-BEAM) : `def`/`defp`/`defmacro` → `Fn`
//! (multi-clauses → `if` sur patterns + gardes `when`, retour
//! implicite), `defmodule`→corps déballé `M_` préfixé, `if`/
//! `unless` stmt+expr, `defstruct`→`Class` init, directives
//! sautées (`import`/`alias`/`use`/`require`/`quote`).

use super::jsj::*;
use super::elp::P;
use juv_eval::json_parse::Json;

/// `def f(a, b \\ 1) [when g] do…end` / `, do: e` — collecte
/// les clauses CONSECUTIVES de même nom → un seul `Fn`.
pub fn def_(p: &mut P) -> Result<Vec<Json>, String> {
    let first = head(p)?;
    let mut clauses = vec![clause(p, first)?];
    // `def f` consécutif de même nom = nouvelle clause.
    loop {
        p.semi();
        if !(p.kw("def") || p.kw("defp")) {
            break;
        }
        let save = p.i;
        p.i += 1;
        let h = match head(p) {
            Ok(h) => h,
            Err(_) => {
                p.i = save;
                break;
            }
        };
        if h.0 != clauses[0].0 {
            p.i = save;
            break;
        }
        clauses.push(clause(p, h)?);
    }
    Ok(vec![super::elps4::merge_clauses(&clauses[0].0, &clauses)?])
}

/// `name(params)` — tête de clause : `(nom, [params bruts])`.
fn head(p: &mut P) -> Result<(String, Vec<Json>), String> {
    p.nl();
    let n = super::elpb::ident(p)?;
    let mut ps = vec![];
    p.nl();
    if !p.at_p(b'(') {
        return Ok((n, ps)); // `def f` sans parens — 0 arg.
    }
    p.i += 1;
    p.nl();
    while !p.at_p(b')') {
        ps.push(param(p)?);
        p.nl();
        if !p.at_op(",") {
            break;
        }
        p.i += 1;
        p.nl();
    }
    p.p(b')')?;
    Ok((n, ps))
}

/// Un param : `x`, `x \\ d`, `^x` (pin→var v0), pattern
/// (`{a,b}`/`[h|t]`/lit.) → `Pair("pat", noeud)` marqueur.
fn param(p: &mut P) -> Result<Json, String> {
    if p.at_op("^") {
        p.i += 1;
    }
    let e = super::elpe::expr(p, 0)?;
    let d = if p.at_op("\\\\") {
        p.i += 1;
        Some(super::elpe::expr(p, 0)?)
    } else {
        None
    };
    Ok(match d {
        Some(d) => obj("Pair", &[("k", e), ("v", d)]),
        None => obj("Pair", &[("k", e), ("v", Json::Null)]),
    })
}

/// Reste d'une clause : `when g` éventuel puis `do`/`do:`.
/// `(nom, params, garde, corps)`.
fn clause(
    p: &mut P,
    h: (String, Vec<Json>),
) -> Result<(String, Vec<Json>, Option<Json>, Vec<Json>), String> {
    let g = if p.kw("when") {
        p.i += 1;
        Some(super::elpe::expr(p, 0)?)
    } else {
        None
    };
    let mut body = super::elpb::do_block(p)?;
    p.nl();
    if p.kw("end") {
        p.i += 1;
    }
    super::elps4::tailify(&mut body);
    Ok((h.0, h.1, g, body))
}

// `defmodule`/`defstruct`/directives/raise : `elps8.rs`.

/// `if`/`unless` stmt → `If` ; expr → `IfExp` (`elps2`).
pub fn if_stmt(p: &mut P) -> Result<Vec<Json>, String> {
    super::elps2::if_common(p, false, false)
}
pub fn unless_stmt(p: &mut P) -> Result<Vec<Json>, String> {
    super::elps2::if_common(p, true, false)
}
pub fn if_expr(p: &mut P, unl: bool) -> Result<Json, String> {
    super::elps2::if_common_expr(p, unl)
}

/// Helper `Fn` Json.
pub(super) fn fn_node(
    n: &str,
    args: Vec<Json>,
    defs: Vec<Json>,
    body: Vec<Json>,
) -> Json {
    obj("Fn", &[
        ("name", js(n)),
        ("args", Json::Arr(args)),
        ("defs", Json::Arr(defs)),
        ("star", Json::Null),
        ("kw", Json::Null),
        ("decs", Json::Arr(vec![])),
        ("body", Json::Arr(body)),
    ])
}
