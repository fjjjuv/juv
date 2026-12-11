//! Patterns `match`/`case` (X1) → Json pyast : `p | q` → PO,
//! `p as n`/`name`/`_` → PA (quirk: `p as n` discards the pattern),
//! littéral/`-n`/attr → PV, `[p…]`/`(p…)`/`p, q` → PS, `*r` →
//! PStar, `{"k": p, **r}` → PM (rest jeté), `Cls(p, k=p)` → PC.

use super::pyp::{a, o, s, P};
use super::pytok::T;
use juv_eval::json_parse::Json;

/// `p, q` → PS; else a lone element.
pub fn pat(p: &mut P) -> Result<Json, String> {
    let x = seqelem(p)?;
    if !p.is_op(",") {
        return Ok(x);
    }
    let mut ps = vec![x];
    while p.eat_op(",") {
        if p.is_op(":") || p.is_id("if") {
            break; // `a, b,:` trailing
        }
        ps.push(seqelem(p)?);
    }
    Ok(o(&[("t", s("PS")), ("ps", a(ps))]))
}

/// `p1 | p2 [as n]`: `as` applies to the whole or (→ PA{n}).
fn seqelem(p: &mut P) -> Result<Json, String> {
    let mut ps = vec![atom_pat(p)?];
    while p.eat_op("|") {
        ps.push(atom_pat(p)?);
    }
    let base = if ps.len() == 1 {
        ps.into_iter().next().unwrap()
    } else {
        o(&[("t", s("PO")), ("ps", a(ps))])
    };
    if p.eat_id("as") {
        let w = p.ident()?;
        return Ok(o(&[("t", s("PA")), ("n", s(&w))]));
    }
    Ok(base)
}

fn atom_pat(p: &mut P) -> Result<Json, String> {
    match p.at().clone() {
        T::Op("*") => {
            p.i += 1;
            let w = if p.is_id("_") {
                p.i += 1;
                "_".into()
            } else {
                p.ident()?
            };
            Ok(o(&[("t", s("PStar")), ("n", s(&w))]))
        }
        T::Op("[") => {
            p.i += 1;
            let mut ps = Vec::new();
            while !p.is_op("]") {
                ps.push(seqelem(p)?);
                if !p.eat_op(",") {
                    break;
                }
            }
            p.need_op("]")?;
            Ok(o(&[("t", s("PS")), ("ps", a(ps))]))
        }
        T::Op("(") => {
            p.i += 1;
            let e = pat(p)?;
            p.need_op(")")?;
            Ok(e)
        }
        T::Op("{") => super::pypat2::mapping(p),
        T::Num(_) | T::Str(_) => super::pypat2::value_pat(p),
        T::Op("-") => {
            p.i += 1;
            let v = atom_pat(p)?;
            Ok(o(&[
                ("t", s("PV")),
                ("e", o(&[
                    ("t", s("UnOp")),
                    ("op", s("USub")),
                    ("v", super::pypat2::v_expr(p, &v)?),
                ])),
            ]))
        }
        T::Id(w) if w == "_" => {
            p.i += 1;
            Ok(o(&[("t", s("PA")), ("n", s("_"))]))
        }
        T::Id(_) => name_pat(p),
        _ => p.err(&juv_rt::terr!("pattern expected", "pattern attendu")),
    }
}

/// `w`, `w.a.b`, `W(p, k=q)`: capture, pointed value or class.
/// `None`/`True`/`False` → Const singleton (even under an attr).
fn name_pat(p: &mut P) -> Result<Json, String> {
    let w = p.ident()?;
    let single = matches!(w.as_str(), "None" | "True" | "False");
    let mut e = match w.as_str() {
        "None" => o(&[("t", s("Const")), ("v", super::pyp::n())]),
        "True" => o(&[("t", s("Const")), ("v", Json::Bool(true))]),
        "False" => o(&[("t", s("Const")), ("v", Json::Bool(false))]),
        _ => o(&[("t", s("Name")), ("id", s(&w))]),
    };
    let mut dotted = false;
    while p.eat_op(".") {
        let at = p.ident()?;
        e = o(&[("t", s("Attr")), ("v", e), ("a", s(&at))]);
        dotted = true;
    }
    if p.is_op("(") {
        return super::pypat2::class_pat(p, e);
    }
    if dotted || single {
        return Ok(o(&[("t", s("PV")), ("e", e)]));
    }
    Ok(o(&[("t", s("PA")), ("n", s(&w))]))
}
