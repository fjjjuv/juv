//! Queue de `pypexpr3.rs` : générateurs de compréhension
//! (`for t in it [if c]`, `async for` accepted), call args
//! (`*a`, `k=v`, `**d`). Subscripts/params/f-strings : `pypexpr5`.

use super::pyp::{a, n, o, s, P};
use super::pytok::T;
use juv_eval::json_parse::Json;

/// `[for|async for] t in it [if c]*` chained → `gs`.
pub fn generators(p: &mut P) -> Result<Vec<Json>, String> {
    let mut gs = Vec::new();
    loop {
        if !p.eat_id("for") && !(p.eat_id("async") && p.eat_id("for")) {
            break;
        }
        let tg = super::pypexpr::testlist(p)?;
        if !p.eat_id("in") {
            return p.err(&juv_rt::terr!("`in` expected in the comprehension", "`in` attendu dans la compréhension"));
        }
        let it = super::pypexpr::orx(p)?;
        let mut ifs = Vec::new();
        while p.eat_id("if") {
            ifs.push(super::pypexpr::orx(p)?);
        }
        gs.push(a(vec![tg, it, a(ifs)]));
    }
    Ok(gs)
}

/// `a, *b, k=v, **d` between `(` `)` → (positionals, [[name,v]]).
pub fn callargs(p: &mut P) -> Result<(Vec<Json>, Vec<Json>), String> {
    let (mut args, mut kws) = (Vec::new(), Vec::new());
    loop {
        if p.is_op(")") {
            break;
        }
        if p.eat_op("**") {
            let v = super::pypexpr::expr(p)?;
            kws.push(a(vec![n(), v]));
        } else if p.eat_op("*") {
            let v = super::pypexpr::expr(p)?;
            args.push(o(&[("t", s("Star")), ("v", v)]));
        } else {
            let save = p.i;
            if let T::Id(w) = p.at().clone() {
                if p.is_op2("=") {
                    p.i += 2;
                    let v = super::pypexpr::expr(p)?;
                    kws.push(a(vec![s(&w), v]));
                } else {
                    p.i = save;
                    args.push(arg_or_comp(p)?);
                }
            } else {
                args.push(arg_or_comp(p)?);
            }
        }
        if !p.eat_op(",") {
            break;
        }
    }
    Ok((args, kws))
}

/// Positional arg — may be a comprehension `(x for x in it)`.
fn arg_or_comp(p: &mut P) -> Result<Json, String> {
    let e = super::pypexpr::expr(p)?;
    if p.is_id("for") || p.is_id("async") {
        let gs = generators(p)?;
        return Ok(o(&[
            ("t", s("Comp")),
            ("set", Json::Bool(false)),
            ("e", e),
            ("gs", a(gs)),
        ]));
    }
    Ok(e)
}

/// `a[i] a[i:j:k] a[i, j]` → slice Json (`List` si `,`).
pub fn subs(p: &mut P) -> Result<Json, String> {
    let mut parts = vec![one_sub(p)?];
    let mut tail = false;
    while p.is_op(",") {
        p.i += 1;
        if p.is_op("]") {
            tail = true;
            break;
        }
        parts.push(one_sub(p)?);
    }
    if parts.len() == 1 && !tail {
        Ok(parts.into_iter().next().unwrap())
    } else {
        Ok(o(&[("t", s("List")), ("elts", a(parts))]))
    }
}

/// `e`, `e:e`, `e:e:e`, `:e`, `::e` → expr ou Slice.
fn one_sub(p: &mut P) -> Result<Json, String> {
    let mut lo = None;
    if !p.is_op(":") {
        lo = Some(super::pypexpr::expr(p)?);
    }
    if !p.is_op(":") {
        return Ok(lo.unwrap_or(n()));
    }
    p.i += 1;
    let mut hi = None;
    if !p.is_op(":") && !p.is_op("]") && !p.is_op(",") {
        hi = Some(super::pypexpr::expr(p)?);
    }
    let mut st = None;
    if p.eat_op(":") && !p.is_op("]") && !p.is_op(",") {
        st = Some(super::pypexpr::expr(p)?);
    }
    Ok(o(&[
        ("t", s("Slice")),
        ("lo", lo.unwrap_or(n())),
        ("hi", hi.unwrap_or(n())),
        ("st", st.unwrap_or(n())),
    ]))
}
