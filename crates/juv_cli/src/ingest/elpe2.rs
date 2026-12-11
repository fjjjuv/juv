//! Atomes Elixir : num/str (`#{}`→concat `str`), `:a`→`"a"`,
//! `true/false/nil`, `(e)`, `fn`→Lambda, `if`/`case`/`cond`/
//! `for`/`receive`/`try` as EXPR (value), unary `-`/`+`/
//! `!`/`not`/`^`(pin)/`&`(capture)/`@`(attr). Littéraux
//! composés `[`/`{`/`%` → `elpe2b`.

use super::jsj::*;
use super::jsl::T;
use super::elp::P;
use juv_eval::json_parse::Json;

pub fn atom(p: &mut P) -> Result<Json, String> {
    p.nl();
    if p.at_op("-") || p.at_op("+") || p.at_op("!") || p.at_op("~")
        || p.kw("not")
    {
        let minus = p.at_op("-");
        let plus = p.at_op("+");
        p.i += 1;
        let v = atom(p)?;
        return Ok(if plus {
            v // `+e` unaire → passage
        } else {
            obj("UnOp", &[("op", js(if minus { "USub" } else { "Not" })),
                ("v", v)])
        });
    }
    if p.at_op("^") {
        p.i += 1;
        return atom(p); // `^x` pin — v0 effacé
    }
    if p.at_op("&") {
        p.i += 1;
        let e = atom(p)?;
        // `&f/N` capture → `lambda _a0.._aN-1: f(_a*)` (routé).
        if p.at_op("/") && matches!(p.at(1), T::Num(_)) {
            p.i += 1;
            let ar = match p.bump() {
                T::Num(n) => n as usize,
                _ => 1,
            };
            let args: Vec<Json> = (0..ar)
                .map(|i| js(&format!("_a{i}")))
                .collect();
            let a: Vec<Json> = (0..ar)
                .map(|i| name(&format!("_a{i}")))
                .collect();
            let v = super::elpe4::call_of(&e, a)?;
            return Ok(obj("Lambda",
                &[("args", Json::Arr(args)), ("v", v)]));
        }
        return Ok(e);
    }
    if p.at_op("@") {
        p.i += 1; // `@attr` en expression → `_at_x`
        let n = super::elpb::ident(p)?;
        return Ok(name(&format!("_at_{n}")));
    }
    let e = match p.bump() {
        T::Num(n) => obj("Const", &[("v", jn(n))]),
        T::Str(s) => super::elpe2b::interp(&s)?,
        T::Id(s) => id_or_kw(p, &s)?,
        T::P(b'(') => {
            let e = super::elpe::expr(p, 0)?;
            p.p(b')')?;
            e
        }
        T::P(b'[') => super::elpe2b::list_or_kw(p)?,
        T::P(b'{') => {
            // tuple `{a, b}` → List v0
            let mut es = vec![];
            while !p.at_p(b'}') {
                es.push(super::elpe::expr(p, 0)?);
                p.nl();
                if !p.at_op(",") {
                    break;
                }
                p.i += 1;
                p.nl();
            }
            p.p(b'}')?;
            obj("List", &[("elts", Json::Arr(es))])
        }
        T::Op("%") => super::elpe2b::map_lit(p)?,
        t => return Err(juv_rt::terr!("expression expected, got {t:?}", "expression attendue, vu {t:?}")),
    };
    super::elpe3::postfix(p, e)
}

/// `Id` : mots-clés `true/false/nil`/`if`/`case`/`cond`/`fn`/
/// `for`/`receive`/`try`, atome `:a`, module `A.b` ou variable.
fn id_or_kw(p: &mut P, s: &str) -> Result<Json, String> {
    Ok(match s {
        "true" => obj("Const", &[("v", Json::Bool(true))]),
        "false" => obj("Const", &[("v", Json::Bool(false))]),
        "nil" => obj("Const", &[("v", Json::Null)]),
        "fn" => return super::elps5::fn_(p),
        "if" | "unless" =>
            return super::elps::if_expr(p, s == "unless"),
        "case" => return super::elps6::case_expr(p),
        "cond" => return super::elps6::cond_expr(p),
        "for" => return super::elps6::for_expr(p),
        "receive" => return super::elps6::receive_expr(p),
        "try" => return super::elps7::try_expr(p),
        "with" => return super::elps7::with_expr(p),
        _ if s.starts_with(':') => {
            // `:x.f` = Erlang module call (`:math.sqrt`).
            if p.at_op(".") && matches!(p.at(1), T::Id(_)) {
                p.i += 1;
                let f = super::elpb::ident(p)?;
                return Ok(name(&format!("{s}.{f}")));
            }
            obj("Const", &[("v", Json::Str(s[1..].into()))])
        }
        _ => {
            let mut e = name(s);
            let mut is_mod = s.chars().next()
                .is_some_and(|c| c.is_ascii_uppercase());
            while p.at_op(".") && matches!(p.at(1), T::Id(_)) {
                p.i += 1;
                let f = super::elpb::ident(p)?;
                e = if is_mod {
                    name(&format!("{}.{f}", super::pyexpr::s(&e, "id")))
                } else {
                    is_mod = false;
                    call(name("jget"), vec![e,
                        obj("Const", &[("v", Json::Str(f))])])
                };
            }
            // `M.f` where `M` is a flattened `defmodule` → bare `f`.
            if is_mod {
                let id = super::pyexpr::s(&e, "id").to_string();
                if let Some((m, f)) = id.rsplit_once('.') {
                    if p.mods.iter().any(|x| x == m) {
                        e = name(f);
                    }
                }
            }
            e
        }
    })
}
