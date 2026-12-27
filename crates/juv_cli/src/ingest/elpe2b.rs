//! Littéraux composés + interpolation Elixir — extraits
//! `elpe2` (≤150) : `[…]`/`[k: v]`/`[h|t]`, `%{…}`/`%S{…}`,
//! `"...#{e}"` → concat `str`.

use super::jsj::*;
use super::jsl::T;
use super::elp::P;
use juv_eval::json_parse::Json;

/// `[a, b]` / `[k: v]` keyword → Dict ; `[h | t]` → `[h] ++ t`.
pub fn list_or_kw(p: &mut P) -> Result<Json, String> {
    p.nl();
    let mut es = vec![];
    let mut ks = vec![];
    let mut is_kw = false;
    while !p.at_p(b']') {
        p.nl();
        if let T::Id(k) = p.peek().clone() {
            if matches!(p.at(1), T::Op(o) if *o == ":")
                && !k.starts_with(':')
            {
                p.i += 2;
                is_kw = true;
                ks.push(obj("Const", &[("v", Json::Str(k))]));
                es.push(super::elpe::expr(p, 0)?);
            } else {
                es.push(super::elpe::expr(p, 0)?);
            }
        } else {
            es.push(super::elpe::expr(p, 0)?);
        }
        p.nl();
        if p.at_op("|") {
            // `[h | t]` — cons: the last pushed is the head.
            p.i += 1;
            let t2 = super::elpe::expr(p, 0)?;
            let h = es.pop().unwrap_or(Json::Null);
            p.p(b']')?;
            return Ok(bin(obj("List", &[("elts", Json::Arr(vec![h]))]),
                "Add", t2));
        }
        if !p.at_op(",") {
            break;
        }
        p.i += 1;
        p.nl();
    }
    p.p(b']')?;
    if is_kw {
        return Ok(obj("Dict",
            &[("ks", Json::Arr(ks)), ("vs", Json::Arr(es))]));
    }
    Ok(obj("List", &[("elts", Json::Arr(es))]))
}

/// `%{k => v, k: v}` / `%S{…}` → Dict (struct v0 = dict +
/// `__struct__` key). Empty `%{}` → Dict.
pub fn map_lit(p: &mut P) -> Result<Json, String> {
    // `%S.T{` — nom de struct pointé éventuel.
    let mut st = Json::Null;
    if matches!(p.peek(), T::Id(s) if s.chars().next()
        .is_some_and(|c| c.is_ascii_uppercase()))
    {
        let mut n = match p.bump() {
            T::Id(s) => s,
            _ => String::new(),
        };
        while p.at_op(".") {
            p.i += 1;
            n = format!("{n}.{}", super::elpb::ident(p)?);
        }
        st = obj("Const", &[("v", Json::Str(n))]);
    }
    p.p(b'{')?;
    p.nl();
    let (mut ks, mut vs) = (vec![], vec![]);
    while !p.at_p(b'}') {
        p.nl();
        // `k: v` (nom suivi de `:`) ou `k => v` (expr).
        let kw = matches!(p.peek(), T::Id(k) if !k.starts_with(':'))
            && matches!(p.at(1), T::Op(o) if *o == ":");
        let k = if kw {
            let s = match p.bump() {
                T::Id(s) => s,
                _ => String::new(),
            };
            p.i += 1; // `:`
            obj("Const", &[("v", Json::Str(s))])
        } else {
            let k = super::elpe::expr(p, 0)?;
            p.nl();
            if p.at_op("=>") {
                p.i += 1;
            }
            k
        };
        ks.push(k);
        vs.push(super::elpe::expr(p, 0)?);
        p.nl();
        if !p.at_op(",") {
            break;
        }
        p.i += 1;
        p.nl();
    }
    p.p(b'}')?;
    if !matches!(st, Json::Null) {
        ks.push(obj("Const", &[("v", Json::Str("__struct__".into()))]));
        vs.push(st);
    }
    Ok(obj("Dict", &[("ks", Json::Arr(ks)), ("vs", Json::Arr(vs))]))
}

/// `"...#{e}…"` → concat `str(a)+str(e)+str(b)` ; `mods` = noms
/// de `defmodule` vus (`M.f` → `f`, propagé au sous-parseur).
pub fn interp(s: &str, mods: &[String]) -> Result<Json, String> {
    if !s.contains("#{") {
        return Ok(obj("Const", &[("v", Json::Str(s.into()))]));
    }
    let mut parts: Vec<Json> = vec![];
    let mut rest = s;
    while let Some(k) = rest.find("#{") {
        if k > 0 {
            parts.push(obj("Const",
                &[("v", Json::Str(rest[..k].into()))]));
        }
        rest = &rest[k + 2..];
        let Some(e) = rest.find('}') else {
            return Err(juv_rt::terr!("`#{{…}}` unclosed", "`#{{…}}` non fermé"));
        };
        let inner = &rest[..e];
        let mut q = super::elp::P {
            t: super::elx::lex(inner)?,
            i: 0,
            mods: mods.to_vec(),
        };
        parts.push(call(name("str"),
            vec![super::elpe::expr(&mut q, 0)?]));
        rest = &rest[e + 1..];
    }
    if !rest.is_empty() {
        parts.push(obj("Const", &[("v", Json::Str(rest.into()))]));
    }
    let mut it = parts.into_iter();
    let mut e = call(name("str"), vec![it.next().unwrap_or(Json::Null)]);
    for x in it {
        e = bin(e, "Add", call(name("str"), vec![x]));
    }
    Ok(e)
}
