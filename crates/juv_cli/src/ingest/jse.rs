//! Expressions JS → Json AST-Python (`pyast.rs`) — Pratt sur
//! `jsj::P`, haut de l'échelle : ternaire > `||` > `&&` > `??` >
//! comparaisons simples (bas : `jse3`, postfixe : `jse2`).
//! `x ?? y` → `x if x is not none else y`.

use super::jse3::bit;
use super::jsj::{call, cmp, js, name, obj, P};
use juv_eval::json_parse::Json;

pub fn expr(p: &mut P) -> Result<Json, String> {
    let c = ors(p)?;
    p.nl_before_cont();
    if p.at_op("?") {
        p.i += 1;
        p.nl();
        let b = expr(p)?;
        p.nl_before_cont();
        p.op(":")?;
        p.nl();
        let o = expr(p)?;
        return Ok(obj("IfExp", &[("test", c), ("b", b), ("o", o)]));
    }
    Ok(c)
}

fn ors(p: &mut P) -> Result<Json, String> {
    let mut vals = vec![ands(p)?];
    loop {
        p.nl_before_cont();
        if !p.at_op("||") {
            break;
        }
        p.i += 1;
        p.nl();
        vals.push(ands(p)?);
    }
    Ok(if vals.len() == 1 {
        vals.pop().unwrap()
    } else {
        obj("BoolOp", &[("op", js("Or")), ("vals", Json::Arr(vals))])
    })
}

fn ands(p: &mut P) -> Result<Json, String> {
    let mut vals = vec![nullish(p)?];
    loop {
        p.nl_before_cont();
        if !p.at_op("&&") {
            break;
        }
        p.i += 1;
        p.nl();
        vals.push(nullish(p)?);
    }
    Ok(if vals.len() == 1 {
        vals.pop().unwrap()
    } else {
        obj("BoolOp", &[("op", js("And")), ("vals", Json::Arr(vals))])
    })
}

/// `x ?? y` → `(x if x is not none else y)` — x évalué deux fois
/// (v0 : ok hors effets de bord).
fn nullish(p: &mut P) -> Result<Json, String> {
    let x = eqs(p)?;
    p.nl_before_cont();
    if !p.at_op("??") {
        return Ok(x);
    }
    p.i += 1;
    p.nl();
    let y = expr(p)?;
    Ok(obj(
        "IfExp",
        &[("test", cmp(x.clone(), "IsNot", obj("Const", &[("v", Json::Null)]))),
          ("b", x), ("o", y)],
    ))
}

fn eqs(p: &mut P) -> Result<Json, String> {
    let l = rel(p)?;
    p.nl_before_cont();
    for (jsop, py) in [("===", "Eq"), ("!==", "NotEq"), ("==", "Eq"), ("!=", "NotEq")] {
        if p.at_op(jsop) {
            p.i += 1;
            p.nl();
            return Ok(cmp(l, py, rel(p)?));
        }
    }
    Ok(l)
}

fn rel(p: &mut P) -> Result<Json, String> {
    let l = bit(p)?;
    p.nl_before_cont();
    for (jsop, py) in [("<", "Lt"), ("<=", "LtE"), (">", "Gt"), (">=", "GtE")] {
        if p.at_op(jsop) {
            p.i += 1;
            p.nl();
            return Ok(cmp(l, py, bit(p)?));
        }
    }
    if p.kw("instanceof") {
        p.i += 1;
        p.nl();
        let r = bit(p)?;
        // Types JS nommés → `type(x) == "…"` (`list`/`dict` ne
        // sont pas des classes Juv — `isinstance` échouerait) ;
        // primitives → faux (pas d'objets boxés) ; sinon classe.
        let ty = || call(name("type"), vec![l.clone()]);
        let s = |v: &str| obj("Const", &[("v", js(v))]);
        return Ok(match (super::pyexpr::tag(&r), super::pyexpr::s(&r, "id")) {
            ("Name", "Array") => cmp(ty(), "Eq", s("list")),
            ("Name", "Map") => cmp(ty(), "Eq", s("dict")),
            ("Name", "Set") => cmp(ty(), "Eq", s("set")),
            ("Name", "Function") => cmp(ty(), "Eq", s("fn")),
            ("Name", "Object") => cmp(ty(), "NotIn", obj("List",
                &[("elts", Json::Arr(["int", "float", "str", "bool",
                    "none", "fn"].iter().map(|v| s(v)).collect()))])),
            ("Name", "Number" | "String" | "Boolean") =>
                obj("Const", &[("v", Json::Bool(false))]),
            _ => call(name("isinstance"), vec![l, r]),
        });
    }
    if p.kw("in") {
        p.i += 1;
        p.nl();
        return Ok(cmp(l, "In", bit(p)?));
    }
    Ok(l)
}
