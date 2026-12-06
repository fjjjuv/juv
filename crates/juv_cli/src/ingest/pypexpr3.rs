//! Atomes composites (X1) : `()` tuple, `[]` liste, `{}` dict/set,
//! compréhensions `for … if …` — args/slices/f-str : `pypexpr4`.

use super::pyp::{a, n, o, s, P};
use juv_eval::json_parse::Json;

/// `(…)` : unitaire `()`, tuple `a,` / `a, b`, groupe simple `(e)`.
pub fn paren(p: &mut P) -> Result<Json, String> {
    p.need_op("(")?;
    if p.eat_op(")") {
        return Ok(o(&[("t", s("List")), ("elts", a(vec![]))]));
    }
    let e = comp_or(p, ")", true)?;
    p.need_op(")")?;
    Ok(e)
}

/// `[…]` : liste littérale ou compréhension `[e for t in it if c]`
/// — un élément seul reste une `List` (`[x]` ≠ `(x)`).
pub fn bracket(p: &mut P) -> Result<Json, String> {
    p.need_op("[")?;
    if p.eat_op("]") {
        return Ok(o(&[("t", s("List")), ("elts", a(vec![]))]));
    }
    let e = comp_or(p, "]", false)?;
    p.need_op("]")?;
    Ok(e)
}

/// Élément puis soit `for` (compréhension) soit `,` (tuple/liste).
/// `unwrap` : `(e)` → e ; `[e]` reste `List` quand unwrap=false.
fn comp_or(p: &mut P, close: &str, unwrap: bool) -> Result<Json, String> {
    let e = star_or(p)?;
    if p.is_id("for") || p.is_id("async") {
        let gs = super::pypexpr4::generators(p)?;
        return Ok(o(&[
            ("t", s("Comp")),
            ("set", Json::Bool(false)),
            ("e", e),
            ("gs", a(gs)),
        ]));
    }
    let mut xs = vec![e];
    let mut tail = false;
    while p.is_op(",") {
        p.i += 1;
        tail = p.is_op(close);
        if tail {
            break;
        }
        xs.push(star_or(p)?);
    }
    if xs.len() == 1 && !tail && unwrap {
        Ok(xs.into_iter().next().unwrap())
    } else {
        Ok(o(&[("t", s("List")), ("elts", a(xs))]))
    }
}

/// `*e` → Star, sinon expr — factorise les boucles `,`.
fn star_or(p: &mut P) -> Result<Json, String> {
    if p.eat_op("*") {
        let v = super::pypexpr::expr(p)?;
        return Ok(o(&[("t", s("Star")), ("v", v)]));
    }
    super::pypexpr::expr(p)
}

/// `{…}` : dict `k: v` / `**d`, set `{e, e}`, ou compréhension.
pub fn brace(p: &mut P) -> Result<Json, String> {
    p.need_op("{")?;
    if p.eat_op("}") {
        return Ok(o(&[
            ("t", s("Dict")),
            ("ks", a(vec![])),
            ("vs", a(vec![])),
        ]));
    }
    if p.is_op("**") {
        return dict_rest(p, Vec::new(), Vec::new());
    }
    let e = super::pypexpr::expr(p)?;
    if p.is_op(":") {
        p.i += 1;
        let v = super::pypexpr::expr(p)?;
        if p.is_id("for") || p.is_id("async") {
            let gs = super::pypexpr4::generators(p)?;
            p.need_op("}")?;
            return Ok(o(&[
                ("t", s("DComp")),
                ("k", e),
                ("v", v),
                ("gs", a(gs)),
            ]));
        }
        return dict_rest(p, vec![e], vec![v]);
    }
    // set littéral ou compréhension
    if p.is_id("for") || p.is_id("async") {
        let gs = super::pypexpr4::generators(p)?;
        return Ok(o(&[
            ("t", s("Comp")),
            ("set", Json::Bool(true)),
            ("e", e),
            ("gs", a(gs)),
        ]));
    }
    let mut xs = vec![e];
    while p.is_op(",") {
        p.i += 1;
        if p.is_op("}") {
            break;
        }
        xs.push(star_or(p)?);
    }
    p.need_op("}")?;
    Ok(o(&[("t", s("SetLit")), ("elts", a(xs))]))
}

/// `, k: v, **d`… après la première paire (ou `{**d` d'entrée).
fn dict_rest(
    p: &mut P,
    mut ks: Vec<Json>,
    mut vs: Vec<Json>,
) -> Result<Json, String> {
    loop {
        if p.eat_op("}") {
            break;
        }
        p.need_op(",")?;
        if p.eat_op("}") {
            break;
        }
        if p.eat_op("**") {
            let v = super::pypexpr::expr(p)?;
            ks.push(n());
            vs.push(v);
        } else {
            let k = super::pypexpr::expr(p)?;
            p.need_op(":")?;
            let v = super::pypexpr::expr(p)?;
            ks.push(k);
            vs.push(v);
        }
    }
    Ok(o(&[("t", s("Dict")), ("ks", a(ks)), ("vs", a(vs))]))
}
