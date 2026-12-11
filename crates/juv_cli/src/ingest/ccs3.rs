//! `if`/`while`/`do`/`switch` du front C. `do s while(c)` →
//! `while true` + `if (!c) break`; `switch` → `If` chain
//! (each `case` must end with `break` — fallthrough refused
//! in v0); `default` → deepest `ore`.

use super::cc::P;
use super::ccs::{body, paren_cond, stmt};
use super::jsj::{cmp, obj};
use super::jsl::T;
use juv_eval::json_parse::Json;

pub fn switch_(p: &mut P) -> Result<Vec<Json>, String> {
    p.i += 1;
    let e = paren_cond(p)?;
    p.p(b'{')?;
    let mut arms: Vec<(Option<Json>, Vec<Json>)> = vec![];
    loop {
        p.semi();
        if p.at_p(b'}') {
            p.i += 1;
            break;
        }
        let key = if p.kw("case") {
            p.i += 1;
            p.nl();
            let c = super::cce::expr(p)?;
            Some(c)
        } else if p.kw("default") {
            p.i += 1;
            None
        } else {
            return Err(juv_rt::terr!("`case`/`default` expected, got {:?}", "`case`/`default` attendu, vu {:?}", p.peek()));
        };
        p.op(":")?;
        let mut cs = vec![];
        while !p.kw("case") && !p.kw("default") && !p.at_p(b'}') {
            if matches!(p.peek(), T::Eof) {
                return Err(juv_rt::terr!("switch unclosed", "switch non fermé"));
            }
            cs.extend(stmt(p)?);
            p.semi();
        }
        // mandatory terminal `break` → remove it.
        if key.is_some()
            && !matches!(cs.last(), Some(x) if super::pyexpr::tag(x) == "Break")
        {
            return Err(juv_rt::terr!("switch : fallthrough not supported (v0)", "switch : fallthrough non supporté (v0)"));
        }
        if matches!(cs.last(), Some(x) if super::pyexpr::tag(x) == "Break") {
            cs.pop();
        }
        arms.push((key, cs));
    }
    // `If` chain: cases in order; `default` = deepest `ore`
    // (`Pass` if absent).
    let mut def = vec![];
    let mut chain = vec![];
    for (k, cs) in arms {
        match k {
            Some(c) => chain.push((c, cs)),
            None => def = cs,
        }
    }
    let mut out = if def.is_empty() { vec![obj("Pass", &[])] } else { def };
    for (c, cs) in chain.into_iter().rev() {
        out = vec![obj("If", &[("test", cmp(e.clone(), "Eq", c)),
            ("body", Json::Arr(cs)), ("ore", Json::Arr(out))])];
    }
    Ok(out)
}

/// `if (c) s [else s]` → `If` (`else if` = `elif` via `ore`).
pub fn if_(p: &mut P) -> Result<Vec<Json>, String> {
    p.i += 1;
    let c = paren_cond(p)?;
    let b = body(p)?;
    p.semi();
    let o = if p.kw("else") {
        p.i += 1;
        if p.kw("if") {
            if_(p)?
        } else {
            body(p)?
        }
    } else {
        vec![]
    };
    Ok(vec![obj("If", &[("test", c), ("body", Json::Arr(b)),
        ("ore", Json::Arr(o))])])
}

/// `while (c) s` → `While`.
pub fn while_(p: &mut P) -> Result<Vec<Json>, String> {
    p.i += 1;
    let c = paren_cond(p)?;
    let b = body(p)?;
    Ok(vec![obj("While", &[("test", c), ("body", Json::Arr(b)), ("ore", Json::Arr(vec![]))])])
}

/// `do s while (c);` → `while true` + `if (!c) break` en queue.
pub fn do_(p: &mut P) -> Result<Vec<Json>, String> {
    p.i += 1;
    p.semi();
    let mut b = body(p)?;
    if !p.kw("while") {
        return Err(juv_rt::terr!("`while` expected after `do`", "`while` attendu après `do`"));
    }
    p.i += 1;
    let c = paren_cond(p)?;
    p.semi();
    b.push(obj("If", &[("test", obj("UnOp", &[("op", super::jsj::js("Not")),
        ("v", c)])), ("body", Json::Arr(vec![obj("Break", &[])])),
        ("ore", Json::Arr(vec![]))]));
    Ok(vec![obj("While", &[("test", super::clx::jnc(1.0)),
        ("body", Json::Arr(b)), ("ore", Json::Arr(vec![]))])])
}
