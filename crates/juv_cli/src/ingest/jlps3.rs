//! `function` Julia (T3) — forme longue `function f(…)…end` et
//! courte `f(…) = e` ; extraits de `jlps` (≤150).

use super::jlp::P;
use super::jlpb::{block, ident};
use super::jsj::*;
use super::jsl::T;
use juv_eval::json_parse::Json;

/// `function name(a, b=1; kw)…end` / `name(a) = e` (court) →
/// `Fn` ; nom pointé `A.f` → `A_f` (v0). `;` kwargs = positional
/// avec défauts (v0).
pub fn func(p: &mut P) -> Result<Vec<Json>, String> {
    let mut n = ident(p)?;
    while p.at_op(".") {
        p.i += 1;
        n = format!("{n}_{}", ident(p)?);
    }
    p.p(b'(')?;
    let (args, defs, star) = params(p)?;
    p.p(b')')?;
    if p.at_op("::") {
        p.i += 1;
        super::jlps::skip_ty(p);
    }
    if p.at_op("=") {
        p.i += 1; // forme courte `f(x) = expr`
        let v = super::jlpe::expr(p, 0)?;
        return Ok(vec![fn_(&n, args, defs, star,
            vec![obj("Return", &[("v", v)])])]);
    }
    let body = block(p)?;
    p.i += 1; // `end`
    Ok(vec![fn_(&n, args, defs, star, body)])
}

/// `a, b=1, c::T, x...` → (args [`Json::Str`], defs alignés,
/// star optionnel). `::T` effacé, `;` = `,` (kwargs v0).
fn params(p: &mut P) -> Result<(Vec<Json>, Vec<Json>, Json), String> {
    p.nl();
    let mut ps: Vec<(String, Option<Json>)> = vec![];
    let mut star = Json::Null;
    loop {
        p.nl();
        if p.at_p(b')') {
            break;
        }
        if matches!(p.peek(), T::Op(";") | T::Op(",")) {
            p.i += 1;
            continue;
        }
        let splat = p.at_op("...") && { p.i += 1; true };
        let mut n = ident(p)?;
        if p.at_op("...") {
            p.i += 1;
            splat_n(&mut n);
        }
        if splat {
            splat_n(&mut n);
        }
        if p.at_op("::") {
            p.i += 1;
            super::jlps::skip_ty(p);
        }
        let d = if p.at_op("=") {
            p.i += 1;
            Some(super::jlpe::expr(p, 0)?)
        } else {
            None
        };
        if n.starts_with('*') {
            star = js(n.trim_start_matches('*'));
        } else {
            ps.push((n, d));
        }
    }
    let args: Vec<Json> = ps.iter().map(|(n, _)| js(n)).collect();
    let defs: Vec<Json> = ps
        .iter()
        .skip_while(|(_, d)| d.is_none())
        .map(|(_, d)| {
            d.clone().unwrap_or(obj("Const", &[("v", Json::Null)]))
        })
        .collect();
    Ok((args, defs, star))
}

fn splat_n(n: &mut String) {
    if !n.starts_with('*') {
        *n = format!("*{n}");
    }
}

/// `def name(args):` — `defs` = suffixe des args (défauts
/// traînants ; `None` dans les défauts intermédiaires = none).
pub(super) fn fn_(
    n: &str,
    args: Vec<Json>,
    defs: Vec<Json>,
    star: Json,
    body: Vec<Json>,
) -> Json {
    obj("Fn", &[
        ("name", js(n)),
        ("args", Json::Arr(args)),
        ("defs", Json::Arr(defs)),
        ("star", star),
        ("kw", Json::Null),
        ("decs", Json::Arr(vec![])),
        ("body", Json::Arr(body)),
    ])
}
