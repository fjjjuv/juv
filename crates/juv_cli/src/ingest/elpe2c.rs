//! Atomes Elixir (suite de `elpe2`) : dispatch `Id` —
//! mots-clés, atome `:a`, module `A.b` ou variable.

use super::elp::P;
use super::jsj::{call, name, obj};
use super::jsl::T;
use juv_eval::json_parse::Json;

/// `Id` : mots-clés `true/false/nil`/`if`/`case`/`cond`/`fn`/
/// `for`/`receive`/`try`, atome `:a`, module `A.b` ou variable.
pub(super) fn id_or_kw(p: &mut P, s: &str) -> Result<Json, String> {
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
