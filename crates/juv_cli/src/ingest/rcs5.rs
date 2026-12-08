//! Patterns `match` : littéraux num/str/bool, `CONST`, `_`,
//! `lo..hi`/`lo..=hi` encadrés → conds `Compare`/`BoolOp`.

use super::jsj::{cmp, js, name, obj};
use super::jsl::T;
use super::rc::P;
use juv_eval::json_parse::Json;

/// Une alternative de pattern → `Option<cond>`.
pub(super) fn one_pat(p: &mut P, m: &Json) -> Result<Option<Json>, String> {
    p.nl();
    match p.peek().clone() {
        T::Num(x) => {
            p.i += 1;
            range_or(p, m, x)
        }
        T::Str(s) => {
            p.i += 1;
            Ok(Some(cmp(m.clone(), "Eq",
                obj("Const", &[("v", Json::Str(s))]))))
        }
        T::Op("-") => {
            p.i += 1;
            let T::Num(x) = p.bump() else {
                return Err("littéral attendu après `-`".into());
            };
            Ok(Some(cmp(m.clone(), "Eq", super::rlx::jnc(-x))))
        }
        T::Op("&") | T::Op("&&") => {
            Err("pattern `&` non supporté (v0)".into())
        }
        T::Id(n) if n == "_" => {
            p.i += 1;
            Ok(None)
        }
        T::Id(n) if n == "true" || n == "false" => {
            p.i += 1;
            Ok(Some(cmp(m.clone(), "Eq", name(&n))))
        }
        T::Id(n)
            if n.chars().next().is_some_and(|c| c.is_uppercase()) =>
        {
            p.i += 1;
            Ok(Some(cmp(m.clone(), "Eq", name(&n))))
        }
        T::Id(n) if !n.starts_with('\'') => {
            Err(format!("pattern liant `{n}` non supporté (v0)"))
        }
        t => Err(format!("pattern non supporté : {t:?}")),
    }
}

/// `x` peut être suivi de `..hi`/`..=hi` → comparaison encadrée.
fn range_or(p: &mut P, m: &Json, x: f64) -> Result<Option<Json>, String> {
    let inc = p.at_op("..=");
    if !inc && !p.at_op("..") {
        return Ok(Some(cmp(m.clone(), "Eq", super::rlx::jnc(x))));
    }
    p.i += 1;
    let T::Num(h) = p.bump() else {
        return Err("borne haute attendue après `..`".into());
    };
    let lo = cmp(m.clone(), "GtE", super::rlx::jnc(x));
    let hi =
        cmp(m.clone(), if inc { "LtE" } else { "Lt" }, super::rlx::jnc(h));
    Ok(Some(obj("BoolOp", &[("op", js("And")),
        ("vals", Json::Arr(vec![lo, hi]))])))
}

