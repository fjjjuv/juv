//! Expressions Julia (T3) — Pratt. `a:s:b` → `range(a, b+1, s)`
//! (bornes **incluses** Julia) ; `c ? t : e` → IfExp ; `^` assoc.
//! droite ; `.x` broadcast → op simple (divergence v0) ; `::T`
//! effacé ; `x isa T` → `jtypeof(x) == "…"`.

use super::jlp::P;
use super::jsj::*;
use super::jsl::T;
use juv_eval::json_parse::Json;

/// (op, bp gauche, bp droit) — droite < gauche = assoc. droite.
fn bp(o: &str) -> Option<(u8, u8)> {
    Some(match o {
        "?" => return Some((2, 1)),
        ":" => (4, 3),
        "||" => (6, 5),
        "&&" => (8, 7),
        "==" | "!=" | "<" | "<=" | ">" | ">=" | "===" | "!==" => (10, 9),
        "|" => (12, 11),
        "&" => (14, 13),
        "<<" | ">>" => (16, 15),
        "+" | "-" | ".+" | ".-" => (18, 17),
        "*" | "/" | "%" | "//" | ".*" | "./" | ".%" => (20, 19),
        "^" | ".^" => (24, 23),
        _ => return None,
    })
}

/// `l : r` → `range(l, r+1)` ; `l : s : r` → `range(l, r+1, s)`.
/// `+1` sur la borne haute — bornes Julia inclusives.
fn range3(a: Json, b: Json, c: Option<Json>) -> Json {
    let hi = bin(c.clone().unwrap_or_else(|| b.clone()), "Add", const_n(1.0));
    let args = if c.is_some() {
        vec![a, hi, b]
    } else {
        vec![a, hi]
    };
    call(name("range"), args)
}

pub fn const_n(n: f64) -> Json {
    obj("Const", &[("v", jn(n))])
}

/// Pratt : `expr(p, min_bp)`. `stmt`/`setter`/`short_fn` :
/// `jlpe7.rs`.
pub fn expr(p: &mut P, bp_min: u8) -> Result<Json, String> {
    let mut l = super::jlpe3::atom(p)?;
    loop {
        p.nl();
        let &T::Op(o) = p.peek() else { break };
        let Some((lb, rb)) = bp(o) else { break };
        if lb < bp_min {
            break;
        }
        p.i += 1;
        if o == "?" {
            let t = expr(p, 5)?; // `:`/`?` exclus (assoc. droite Julia)
            p.op(":")?;
            let e = expr(p, 0)?;
            l = obj("IfExp", &[("b", t), ("test", l), ("o", e)]);
            continue;
        }
        if o == ":" {
            let mid = expr(p, rb)?;
            // `a:s:b` — second `:` enchaîné (step).
            if p.at_op(":") {
                p.i += 1;
                let hi = expr(p, rb)?;
                l = range3(l, mid, Some(hi));
            } else {
                l = range3(l, mid, None);
            }
            continue;
        }
        let r = expr(p, rb)?;
        l = super::jlpe6::infix(p, &mut l, o, r)?;
    }
    Ok(l)
}
