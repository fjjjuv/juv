//! `unary_or_id` + `postfix` Julia (T3) — extraits `jlpe` (≤150).

use super::jlp::P;
use super::jlpb::ident;
use super::jsj::*;
use super::jsl::T;
use juv_eval::json_parse::Json;

/// `-e`, `~e`, `!e`, ident/keyword → postfix.
pub(super) fn unary_or_id(p: &mut P) -> Result<Json, String> {
    if p.at_op("-") {
        p.i += 1;
        let e = atom_high(p)?;
        return Ok(obj("UnOp", &[("op", js("USub")), ("v", e)]));
    }
    if p.at_op("~") {
        p.i += 1;
        let e = atom_high(p)?;
        return Ok(obj("UnOp", &[("op", js("Invert")), ("v", e)]));
    }
    if p.at_op("!") {
        p.i += 1;
        let e = atom_high(p)?;
        return Ok(obj("UnOp", &[("op", js("Not")), ("v", e)]));
    }
    match p.peek().clone() {
        T::Id(s) => {
            p.i += 1;
            let e = match s.as_str() {
                "true" => obj("Const", &[("v", Json::Bool(true))]),
                "false" => obj("Const", &[("v", Json::Bool(false))]),
                "nothing" | "missing" | "undef" =>
                    obj("Const", &[("v", Json::Null)]),
                "pi" | "π" => super::jlpe::const_n(std::f64::consts::PI),
                "Inf" | "Inf64" => super::jlpe::const_n(f64::INFINITY),
                "NaN" => super::jlpe::const_n(f64::NAN),
                "end" => obj("Name", &[("id", js("__end"))]),
                _ => obj("Name", &[("id", js(&s))]),
            };
            postfix(p, e)
        }
        t => Err(juv_rt::terr!("expression expected, got {t:?}", "expression attendue, vu {t:?}")),
    }
}

/// Opérande d'un unaire : haute priorité (postfixe + `^`).
fn atom_high(p: &mut P) -> Result<Json, String> {
    let mut l = super::jlpe3::atom(p)?;
    // `^` binds tighter than unary: `-2^2` = `-(2^2)`.
    while p.at_op("^") || p.at_op(".^") {
        p.i += 1;
        let r = super::jlpe::expr(p, 23)?;
        l = bin(l, "Pow", r);
    }
    Ok(l)
}

/// Postfix: `f(…)` (routing), `v[i,…]` → chained `lget`,
/// `x.y` → `jget`, `f.(x)` → `map`, `x isa T`.
pub fn postfix(p: &mut P, mut e: Json) -> Result<Json, String> {
    loop {
        if p.at_p(b'(') {
            p.i += 1;
            p.nl();
            let mut a = vec![];
            while !p.at_p(b')') {
                if p.at_op("...") {
                    return Err(juv_rt::terr!("`f(x...)` not supported (v0)", "`f(x...)` non supporté (v0)"));
                }
                a.push(super::jlpe5::arg(p)?);
                p.nl();
                if !p.at_op(",") {
                    break;
                }
                p.i += 1;
                p.nl();
            }
            p.p(b')')?;
            e = super::jlpe2::call_of(p, &super::jlpe5::name_of(&e), a)?;
        } else if p.at_p(b'[') {
            p.i += 1;
            p.nl();
            while !p.at_p(b']') {
                let i = super::jlpe5::index_expr(p, &e)?;
                e = match super::jlpe5::slice_of(&e, &i) {
                    Some(s) => s, // `v[a:b]` → Slice
                    None => call(name("lget"), vec![e, i]),
                };
                p.nl();
                if !p.at_op(",") {
                    break;
                }
                p.i += 1;
                p.nl();
            }
            p.p(b']')?;
        } else if p.at_op(".") {
            p.i += 1;
            if p.at_p(b'(') {
                // `f.(x)` → `map(f, x)` (broadcast v0).
                p.i += 1;
                let x = super::jlpe::expr(p, 0)?;
                p.p(b')')?;
                e = call(name("map"), vec![e, x]);
            } else if let T::Op(o) = p.peek() {
                // `A .+ b` broadcasting — refus clair (v0).
                return Err(juv_rt::terr!("broadcast `.{o}` not supported (v0)", "broadcast `.{o}` non supporté (v0)"));
            } else {
                let f = ident(p)?;
                e = call(name("jget"), vec![e, obj("Const",
                    &[("v", Json::Str(f))])]);
            }
        } else if p.kw("isa") {
            p.i += 1;
            let ty = ident(p)?;
            e = super::jlpe6::isa(e, &ty);
        } else {
            return Ok(e);
        }
    }
}

// `name_of`/`index_expr` : `jlpe5.rs`.
