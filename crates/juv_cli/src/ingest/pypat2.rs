//! `pypat` queue : littéraux `Num`/`Str` → PV{Const}, mapping
//! `{"k": p, **rest}` → PM (rest jeté — quirk pyast), et
//! extracting a PV's `e` for `-lit` (UnOp in MatchValue).

use super::pyp::{a, o, s, P};
use super::pytok::T;
use juv_eval::json_parse::Json;

/// Littéral : `Num`/`Str` → PV{Const v}.
pub fn value_pat(p: &mut P) -> Result<Json, String> {
    let v = match p.at().clone() {
        T::Num(v) => Json::Num(v),
        T::Str(v) => Json::Str(v),
        _ => return p.err(&juv_rt::terr!("literal expected", "littéral attendu")),
    };
    p.i += 1;
    Ok(o(&[
        ("t", s("PV")),
        ("e", o(&[("t", s("Const")), ("v", v)])),
    ]))
}

/// `{"k": p, "k2": q, **rest}` → PM (rest ignoré — quirk pyast).
pub fn mapping(p: &mut P) -> Result<Json, String> {
    p.need_op("{")?;
    let (mut ks, mut ps) = (Vec::new(), Vec::new());
    while !p.is_op("}") {
        if p.eat_op("**") {
            p.ident()?; // **rest: discarded by pyast
        } else {
            let k = super::pypexpr::expr(p)?;
            p.need_op(":")?;
            ks.push(k);
            ps.push(super::pypat::pat(p)?);
        }
        if !p.eat_op(",") {
            break;
        }
    }
    p.need_op("}")?;
    Ok(o(&[("t", s("PM")), ("ks", a(ks)), ("ps", a(ps))]))
}

/// `Cls(p1, p2, k=q)` → PC — positional patterns then `name=pat`.
pub fn class_pat(p: &mut P, c: Json) -> Result<Json, String> {
    p.i += 1; // (
    let (mut ps, mut ka, mut kp) = (Vec::new(), Vec::new(), Vec::new());
    while !p.is_op(")") {
        let save = p.i;
        if let T::Id(w) = p.at().clone() {
            if p.is_op2("=") {
                p.i += 2;
                ka.push(s(&w));
                kp.push(super::pypat::pat(p)?);
            } else {
                p.i = save;
                ps.push(super::pypat::pat(p)?);
            }
        } else {
            ps.push(super::pypat::pat(p)?);
        }
        if !p.eat_op(",") {
            break;
        }
    }
    p.need_op(")")?;
    Ok(o(&[
        ("t", s("PC")),
        ("c", c),
        ("ps", a(ps)),
        ("ka", a(ka)),
        ("kp", a(kp)),
    ]))
}

/// Retrieves a PV's `e` (to wrap it in UnOp `-lit`).
pub fn v_expr(_p: &P, pat: &Json) -> Result<Json, String> {
    if super::pyexpr::tag(pat) == "PV" {
        if let Some(e) = super::pyexpr::get(pat, "e") {
            return Ok(e.clone());
        }
    }
    _p.err(&juv_rt::terr!("`-lit` expected in the pattern", "`-lit` attendu dans le pattern"))
}
