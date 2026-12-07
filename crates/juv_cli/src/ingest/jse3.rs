//! Bas de l'échelle Pratt JS (`jse.rs`) : bitwise > additif >
//! multiplicatif > `**` (droite-assoc, JS interdit `-x**2` — on
//! suit) > unaire > postfixe (`jse2`).

use super::jse2::postfix;
use super::jsj::{bin, call, js, name, obj, P};
use super::jsl::T;
use juv_eval::json_parse::Json;

pub fn bit(p: &mut P) -> Result<Json, String> {
    let mut l = add(p)?;
    loop {
        p.nl_before_cont();
        if p.at_op(">>>") {
            return Err(">>> non supporté v0".into());
        }
        let py = [
            ("|", "BitOr"), ("&", "BitAnd"), ("^", "BitXor"),
            ("<<", "LShift"), (">>", "RShift"),
        ]
        .iter()
        .find(|(jsop, _)| p.at_op(jsop))
        .map(|(_, py)| *py);
        let Some(py) = py else { return Ok(l) };
        p.i += 1;
        p.nl();
        l = bin(l, py, add(p)?);
    }
}

fn add(p: &mut P) -> Result<Json, String> {
    let mut l = mul(p)?;
    loop {
        p.nl_before_cont();
        let py = if p.at_op("+") {
            "Add"
        } else if p.at_op("-") {
            "Sub"
        } else {
            return Ok(l);
        };
        p.i += 1;
        p.nl();
        l = bin(l, py, mul(p)?);
    }
}

fn mul(p: &mut P) -> Result<Json, String> {
    let mut l = unary(p)?;
    loop {
        p.nl_before_cont();
        let py = match p.peek() {
            T::Op("*") => "Mult",
            T::Op("/") => "Div",
            T::Op("%") => "Mod",
            _ => return Ok(l),
        };
        p.i += 1;
        p.nl();
        l = bin(l, py, unary(p)?);
    }
}

/// `a ** b` droit-associatif (`a**b**c` = `a**(b**c)`).
fn pow(p: &mut P) -> Result<Json, String> {
    let l = postfix(p)?;
    p.nl_before_cont();
    if p.at_op("**") {
        p.i += 1;
        p.nl();
        return Ok(bin(l, "Pow", unary(p)?));
    }
    Ok(l)
}

fn unary(p: &mut P) -> Result<Json, String> {
    p.nl();
    for (jsop, py) in [("!", "Not"), ("-", "USub"), ("~", "Invert")] {
        if p.at_op(jsop) {
            p.i += 1;
            return Ok(obj("UnOp", &[("op", js(py)), ("v", unary(p)?)]));
        }
    }
    if p.at_op("+") {
        p.i += 1;
        return unary(p);
    }
    if p.kw("typeof") {
        p.i += 1;
        return Ok(call(name("type"), vec![unary(p)?]));
    }
    if p.kw("await") {
        p.i += 1;
        return unary(p); // les ponts sont synchrones (comme X1)
    }
    if p.kw("delete") {
        p.i += 1;
        return Ok(obj("Del", &[("tg", Json::Arr(vec![unary(p)?]))]));
    }
    if p.kw("void") {
        return Err("void non supporté v0".into());
    }
    if p.at_op("++") || p.at_op("--") {
        return Err("++/-- en expression non supportés v0".into());
    }
    pow(p)
}
