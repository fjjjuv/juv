//! Atomes R (T3) : `T/F/NULL/NA/NaN/Inf`, ident pointés,
//! `(e)`, `if (c) e else e` → IfExp, `function(x) e` → Lambda
//! (multi-stmt block → `FnExpr` marker, resolved by `f <- f`),
//! unaires `-x +x !x ~x ?x`. `-2^2` = `-(2^2)` (unair < `^`).

use super::jsj::*;
use super::jsl::T;
use super::rrp::P;
use juv_eval::json_parse::Json;

pub fn atom(p: &mut P) -> Result<Json, String> {
    match p.peek().clone() {
        T::Num(n) => {
            p.i += 1;
            super::rrpe3::postfix(p, obj("Const", &[("v", jn(n))]))
        }
        T::Str(s) => {
            p.i += 1;
            super::rrpe3::postfix(p, obj("Const", &[("v", Json::Str(s))]))
        }
        T::P(b'(') => {
            p.i += 1;
            p.nl();
            let e = super::rrpe::expr(p, 0)?;
            p.nl();
            p.p(b')')?;
            super::rrpe3::postfix(p, e)
        }
        T::Op("-") | T::Op("+") => {
            let neg = p.at_op("-");
            p.i += 1;
            let e = high(p)?; // `^` lie plus fort : `-2^2` = `-(2^2)`
            let e = if neg {
                obj("UnOp", &[("op", js("USub")), ("v", e)])
            } else {
                e
            };
            super::rrpe3::postfix(p, e)
        }
        T::Op("!") => {
            p.i += 1;
            let v = high(p)?;
            super::rrpe3::postfix(
                p,
                obj("UnOp", &[("op", js("Not")), ("v", v)]),
            )
        }
        T::Op("~") | T::Op("?") => {
            p.i += 1;
            let e = atom(p)?; // formule/help effacés
            super::rrpe3::postfix(p, e)
        }
        T::Id(s) => id_or_kw(p, &s),
        t => Err(juv_rt::terr!("expression expected, got {t:?}", "expression attendue, vu {t:?}")),
    }
}

/// Opérande unaire : postfixe + `^` (droite, forte).
fn high(p: &mut P) -> Result<Json, String> {
    let mut l = atom(p)?;
    while p.at_op("^") {
        p.i += 1;
        let r = super::rrpe::expr(p, 25)?;
        l = call(name("n_pow"), vec![l, r]); // B19 vectorisé
    }
    Ok(l)
}

/// Ident / literal keyword / `if` / `function`.
fn id_or_kw(p: &mut P, s: &str) -> Result<Json, String> {
    p.i += 1;
    let e = match s {
        "T" | "TRUE" => obj("Const", &[("v", Json::Bool(true))]),
        "F" | "FALSE" => obj("Const", &[("v", Json::Bool(false))]),
        "NULL" | "NA" | "NA_character_" | "NA_integer_" |
        "NA_real_" | "NA_complex_" | "None" =>
            obj("Const", &[("v", Json::Null)]),
        "NaN" => obj("Const", &[("v", jn(f64::NAN))]),
        "Inf" => obj("Const", &[("v", jn(f64::INFINITY))]),
        "pi" => obj("Const", &[("v", jn(std::f64::consts::PI))]),
        "if" => return if_expr(p),
        "function" => return lambda(p),
        "break" | "next" => obj("Name", &[("id", js(&format!("__{s}")))]),
        _ => obj("Name", &[("id", js(s))]),
    };
    super::rrpe3::postfix(p, e)
}

/// `if (c) e else e` (expression) → `IfExp`. Corps `{…}` →
/// last stmt if lone `ExprStmt`/`Return`.
pub fn if_expr(p: &mut P) -> Result<Json, String> {
    p.p(b'(')?;
    let c = super::rrpe::expr(p, 0)?;
    p.p(b')')?;
    let b = one_expr(p)?;
    p.nl();
    let o = if p.kw("else") {
        p.i += 1;
        if p.kw("if") {
            p.i += 1;
            if_expr(p)?
        } else {
            one_expr(p)?
        }
    } else {
        obj("Const", &[("v", Json::Null)])
    };
    Ok(obj("IfExp", &[("b", b), ("test", c), ("o", o)]))
}

/// Un stmt de corps → son expression (ExprStmt/Return).
fn one_expr(p: &mut P) -> Result<Json, String> {
    use super::pyexpr::{get, tag};
    let (b, _) = super::rrpb::body(p)?;
    let [s] = b.as_slice() else {
        return Err(juv_rt::terr!("expression body expected (1 stmt)", "corps d'expression attendu (1 stmt)"));
    };
    match tag(s) {
        "ExprStmt" | "Return" => get(s, "v").cloned()
            .ok_or_else(|| juv_rt::terr!("expr expected", "expr attendue")),
        _ => Err(juv_rt::terr!("expression body expected (1 stmt)", "corps d'expression attendu (1 stmt)")),
    }
}

/// `function(args) e|{…}` → `Lambda` (expr unique) ou marqueur
/// `FnExpr` (block — resolved to `Fn` by `name <- function`).
pub fn lambda(p: &mut P) -> Result<Json, String> {
    let (args, defs, star) = super::rrps2::params(p)?;
    let (b, braced) = super::rrpb::body(p)?;
    let [s] = b.as_slice() else {
        return Ok(obj("FnExpr", &[("args", Json::Arr(args)),
            ("defs", Json::Arr(defs)), ("star", star),
            ("body", Json::Arr(b))]));
    };
    use super::pyexpr::{get, tag};
    let v = match tag(s) {
        "ExprStmt" | "Return" => get(s, "v").cloned()
            .ok_or_else(|| juv_rt::terr!("expr expected", "expr attendue"))?,
        _ if braced => return Ok(obj("FnExpr", &[
            ("args", Json::Arr(args)), ("defs", Json::Arr(defs)),
            ("star", star), ("body", Json::Arr(b))])),
        _ => s.clone(),
    };
    Ok(obj("Lambda", &[("args", Json::Arr(args)), ("v", v)]))
}
