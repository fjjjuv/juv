//! Expressions R (T3) — Pratt : `^` droite, `:`→`range` incl.,
//! `%x%` customs, `|`/`&` court-circuit, `|>` pipe, `~` formule
//! erased. `<-`/`<<-`/`=`/`->`/`->>` assign chains at stmt.

use super::jsj::*;
use super::jsl::T;
use super::rrp::P;
use juv_eval::json_parse::Json;

/// (bp gauche, bp droit) — droite > gauche = assoc. GAUCHE
/// (`a-b-c`→`(a-b)-c`) ; droite < gauche = assoc. droite (`^`).
fn bp(o: &str) -> Option<(u8, u8)> {
    Some(match o {
        "|>" => (3, 4),
        "~" => (4, 5),
        "||" => (6, 7),
        "|" => (6, 7),
        "&&" => (8, 9),
        "&" => (8, 9),
        "==" | "!=" | "<" | "<=" | ">" | ">=" => (10, 11),
        "+" | "-" => (14, 15),
        "*" | "/" => (16, 17),
        ":" => (18, 19),
        "^" => (26, 25), // assoc. droite (`2^3^2` = `2^(3^2)`)
        _ if o.starts_with('%') && o.ends_with('%') => (16, 17),
        _ => return None,
    })
}

/// Pratt : `expr(p, min_bp)`.
pub fn expr(p: &mut P, bp_min: u8) -> Result<Json, String> {
    let mut l = super::rrpe2::atom(p)?;
    loop {
        p.nl();
        let &T::Op(o) = p.peek() else { break };
        let Some((lb, rb)) = bp(o) else { break };
        if lb < bp_min {
            break;
        }
        p.i += 1;
        let r = expr(p, rb)?;
        l = super::rrpe3::infix(o, l, r)?;
    }
    Ok(l)
}

/// Statement-expression: R assign chain + `f <- function`.
/// `a <- b <- v` → `b = v ; a = b` ; `v -> a -> b` → `a = v ;
/// b = a`. Cibles Name / `lget`/`jget` → Assign / `lset`/`jset`.
pub fn stmt(p: &mut P) -> Result<Vec<Json>, String> {
    // `f <- function(…) {…}` → named Fn (multi-stmt possible).
    if let (T::Id(n), T::Op(o)) = (p.at(0).clone(), p.at(1).clone()) {
        if matches!(o.as_ref(), "<-" | "<<-" | "=")
            && matches!(p.at(2), T::Id(s) if s == "function")
        {
            p.i += 2;
            return Ok(vec![super::rrps2::func(p, &n)?]);
        }
    }
    let mut es = vec![expr(p, 0)?];
    let mut ops = vec![];
    loop {
        let &T::Op(o) = p.peek() else { break };
        if !matches!(o, "<-" | "<<-" | "=" | "->" | "->>") {
            break;
        }
        ops.push(o);
        p.i += 1;
        es.push(expr(p, 0)?);
    }
    if ops.is_empty() {
        return Ok(vec![obj("ExprStmt", &[("v", es.pop().unwrap())])]);
    }
    // Right→left for `<-`, left→right for `->`.
    let mut out = vec![];
    if ops.iter().all(|o| o.ends_with('>')) {
        for j in 0..ops.len() {
            out.push(setter(es[j + 1].clone(), es[j].clone())?);
        }
    } else {
        for j in (0..ops.len()).rev() {
            if ops[j].ends_with('>') {
                out.push(setter(es[j + 1].clone(), es[j].clone())?);
            } else {
                out.push(setter(es[j].clone(), es[j + 1].clone())?);
            }
        }
    }
    Ok(out)
}

/// `e = v` : Name→`Assign` ; `lget`/`jget`→`lset`/`jset`
/// (`lps3` pattern); `e` FnExpr marker → guided error.
pub(super) fn setter(e: Json, v: Json) -> Result<Json, String> {
    use super::pyexpr::{arr, s, tag};
    match tag(&e) {
        "Name" => Ok(obj("Assign", &[("tg", Json::Arr(vec![e])), ("v", v)])),
        "Call" => {
            let f = super::pyexpr::get(&e, "f").unwrap_or(&Json::Null);
            let set = match s(f, "id") {
                "jget" => "jset",
                "lget" => "lset",
                _ => return Err(juv_rt::terr!("target of assignment expected", "cible d'assignation attendue")),
            };
            let mut a = arr(&e, "a").to_vec();
            a.push(v);
            Ok(obj("ExprStmt", &[("v", call(name(set), a))]))
        }
        "FnExpr" => Err(juv_rt::terr!("anonymous function: `nom <- function` expected", "fonction anonyme : `nom <- function` attendu")),
        _ => Err(juv_rt::terr!("target of assignment expected", "cible d'assignation attendue")),
    }
}
