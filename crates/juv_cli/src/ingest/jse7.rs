//! Appel `f(a, …)` + slice `v[lo:hi[:st]]` (`jse2` = postfixe).
//! `g()` sur `function*` → `jgen(g())` (itérateur `.next()`).

use super::jse::expr;
use super::jsj::{obj, P};
use super::jsm;
use juv_eval::json_parse::Json;

pub fn call_expr(p: &mut P, f: Json) -> Result<Json, String> {
    p.open(b'(')?;
    let mut a = vec![];
    while !p.at_p(b')') {
        if p.at_op("...") {
            p.i += 1;
            a.push(obj("Star", &[("v", expr(p)?)]));
        } else {
            a.push(expr(p)?);
        }
        p.nl();
        if !p.at_op(",") { break; }
        p.i += 1;
        p.nl();
    }
    p.close(b')')?;
    // `g()` où g est `function*` → `jgen(g())` (itérateur `.next()`).
    let g = super::pyexpr::tag(&f) == "Name"
        && p.gens.contains(&super::pyexpr::s(&f, "id").to_string());
    Ok(if g {
        super::jsj::call(super::jsj::name("jgen"), vec![jsm::callee(f, a)])
    } else {
        jsm::callee(f, a)
    })
}

/// `v[lo:hi[:st]]` — `lo` éventuellement déjà lu ; produit
/// `Sub{v, Slice{lo,hi,st}}`.
pub fn slice(p: &mut P, v: Json, lo: Option<Json>) -> Result<Json, String> {
    let eat = |p: &mut P| -> Result<Option<Json>, String> {
        if p.at_op(":") || p.at_p(b']') {
            Ok(None)
        } else {
            Ok(Some(expr(p)?))
        }
    };
    let nxt = |p: &mut P| -> Result<Option<Json>, String> {
        Ok(if p.at_op(":") { p.i += 1; p.nl(); eat(p)? } else { None })
    };
    let hi = nxt(p)?;
    let st = nxt(p)?;
    let sl = obj(
        "Slice",
        &[("lo", lo.unwrap_or(Json::Null)), ("hi", hi.unwrap_or(Json::Null)),
          ("st", st.unwrap_or(Json::Null))],
    );
    Ok(obj("Sub", &[("v", v), ("s", sl)]))
}
