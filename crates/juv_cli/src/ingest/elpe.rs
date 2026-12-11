//! Expressions Elixir (T3-BEAM) — Pratt : `|>`/`..`/`//`/`in`/
//! `&&`/`||`/`and`/`or`/`==`/`===`/`<>`/`++`/`+`/`*`/`::`,
//! unaires `-`/`!`/`not`/`^`(pin effacé). `=` match → Assign
//! string at stmt level.

use super::jsj::*;
use super::jsl::T;
use super::elp::P;
use juv_eval::json_parse::Json;

/// (bp gauche, bp droit) — droite > gauche = assoc. GAUCHE.
fn bp(o: &str) -> Option<(u8, u8)> {
    Some(match o {
        "|>" => (3, 4),
        "||" | "|||" | "or" => (5, 6),
        "&&" | "&&&" | "and" => (7, 8),
        "==" | "!=" | "===" | "!==" | "<" | "<=" | ">" | ">=" => (10, 11),
        "in" => (10, 11),
        ".." => (14, 16), // `a..b` : borne droite non-`..`
        "//" => (15, 16), // `a..b//s` — step
        "+" | "-" | "++" | "--" | "<>" => (16, 17),
        "*" | "/" => (18, 19),
        "::" => (22, 21), // assoc. droite (cons/typespec)
        _ => return None,
    })
}

/// Pratt: `expr(p, min_bp)`. `in`/`not in` are word-Ids.
pub fn expr(p: &mut P, bp_min: u8) -> Result<Json, String> {
    let mut l = super::elpe2::atom(p)?;
    loop {
        p.nl();
        let o = match p.peek() {
            T::Op(o) => *o,
            T::Id(s) if ["in", "and", "or"].contains(&s.as_str())
                && p.i > 0 => match s.as_str() {
                    "and" => "and",
                    "or" => "or",
                    _ => "in",
                },
            _ => break,
        };
        let Some((lb, rb)) = bp(o) else { break };
        if lb < bp_min {
            break;
        }
        p.i += 1;
        let r = expr(p, rb)?;
        l = super::elpe3::infix(p, o, l, r)?;
    }
    Ok(l)
}

/// Statement: `x = e` (match-assign) / `a = b = v` chain /
/// expression seule. Cible Name/`Sub`/`jget` → Assign/`lset`.
pub fn stmt(p: &mut P) -> Result<Vec<Json>, String> {
    // `def f(…), do: e` handled upstream; here exprs/assigns.
    let mut es = vec![expr(p, 0)?];
    let mut n_eq = 0;
    while p.at_op("=") {
        p.i += 1;
        n_eq += 1;
        es.push(expr(p, 0)?);
    }
    if n_eq == 0 {
        return Ok(vec![obj("ExprStmt", &[("v", es.pop().unwrap())])]);
    }
    // `a = b = v` → droite→gauche : `b = v ; a = b`.
    let mut out = vec![];
    for j in (0..n_eq).rev() {
        out.extend(setter(es[j].clone(), es[j + 1].clone())?);
    }
    Ok(out)
}

/// `tgt = v`: Name→`Assign`; `Sub`→`Assign` (native Juv
/// `v[i]=x`); tuple/list → `_dN` destructuring (pattern
/// `rcs4`) ; `_` → rien.
pub(super) fn setter(t: Json, v: Json) -> Result<Vec<Json>, String> {
    use super::pyexpr::{s, tag};
    match tag(&t) {
        "Name" if s(&t, "id") == "_" =>
            Ok(vec![obj("ExprStmt", &[("v", v)])]),
        "Name" | "Sub" =>
            Ok(vec![obj("Assign",
                &[("tg", Json::Arr(vec![t])), ("v", v)])]),
        "Call" => {
            // `jget(m,"k") = v` → `jset` (maps).
            let f = super::pyexpr::get(&t, "f").unwrap_or(&Json::Null);
            let set = match s(f, "id") {
                "jget" => "jset",
                "lget" => "lset",
                _ => return Err(juv_rt::terr!("target of match expected", "cible de match attendue")),
            };
            let mut a = super::pyexpr::arr(&t, "a").to_vec();
            a.push(v);
            Ok(vec![obj("ExprStmt", &[("v", call(name(set), a))])])
        }
        "List" | "Tpl" => super::elps4::destructure(&t, v),
        _ => Err(juv_rt::terr!("target of match expected", "cible de match attendue")),
    }
}
