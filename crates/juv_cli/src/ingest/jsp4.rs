//! `try…catch…finally` → `Try`; `switch`: group parse
//! + émission `Match` (cases vides groupées `PO`, `default`→`PA`,
//! body closed by break/return/raise/continue required — else
//! `jsp5` emits the fallthrough flags).

use super::jse::expr;
use super::jsj::{js, obj, P};
use super::jsp::suite;
use super::jsl::T;
use super::pyexpr::tag;
use juv_eval::json_parse::Json;

/// Groupe de case `(valeurs, est_default, corps)`.
pub type Groupe = (Vec<Json>, bool, Vec<Json>);

/// `try {b} [catch (e) {h}] [finally {f}]` → Try; the exception
/// type is ignored (`except e:` catches all — v0).
pub fn try_(p: &mut P) -> Result<Json, String> {
    p.i += 1;
    let body = suite(p)?;
    let mut hs = vec![];
    p.nl();
    if p.kw("catch") {
        p.i += 1;
        p.nl();
        let nm = if p.at_p(b'(') {
            p.open(b'(')?;
            let T::Id(n) = p.bump() else { return Err(juv_rt::terr!("catch (e) expected", "catch (e) attendu")) };
            p.close(b')')?;
            Json::Str(n)
        } else {
            Json::Null
        };
        hs.push(Json::Arr(
            vec![Json::Null, nm, Json::Arr(suite(p)?)]));
        p.nl();
    }
    let fin = if p.kw("finally") {
        p.i += 1;
        suite(p)?
    } else {
        vec![]
    };
    if hs.is_empty() && fin.is_empty() {
        return Err(juv_rt::terr!("try without catch/finally", "try sans catch/finally"));
    }
    Ok(obj(
        "Try",
        &[("body", Json::Arr(body)), ("hs", Json::Arr(hs)),
          ("ore", Json::Arr(vec![])), ("fin", Json::Arr(fin))],
    ))
}

/// Corps `{…}` du switch → groupes (valeurs, default, stmts).
/// Subject `e` is consumed by the caller (`jsp5::switch_`).
pub fn parse_switch(p: &mut P) -> Result<Vec<Groupe>, String> {
    let mut cs: Vec<Groupe> = vec![];
    let mut pending: Vec<Json> = vec![];
    let mut pend_def = false;
    loop {
        p.nl();
        if p.at_p(b'}') {
            p.i += 1;
            break;
        }
        if matches!(p.peek(), T::Eof) {
            return Err(juv_rt::terr!("'}}' missing", "'}}' manquant"));
        }
        if p.kw("case") {
            p.i += 1;
            let v = expr(p)?;
            p.op(":")?;
            pending.push(v);
            continue;
        }
        if p.kw("default") {
            p.i += 1;
            p.op(":")?;
            pend_def = true;
            continue;
        }
        if pending.is_empty() && !pend_def {
            return Err(juv_rt::terr!("statement outside case/default", "statement hors case/default"));
        }
        let mut body = vec![];
        loop {
            p.nl();
            while p.at_op(";") {
                p.i += 1;
                p.nl();
            }
            if p.at_p(b'}') || p.kw("case") || p.kw("default")
                || matches!(p.peek(), T::Eof)
            {
                break;
            }
            body.extend(suite(p)?);
            super::jsj2::boundary(p)?;
        }
        cs.push((std::mem::take(&mut pending), pend_def, body));
        pend_def = false;
    }
    if !pending.is_empty() || pend_def {
        return Err(juv_rt::terr!("empty case at end of switch", "case vide en fin de switch"));
    }
    Ok(cs)
}

/// Valid `Match` path? Each non-empty body ends
/// (last stmt = break/return/raise/continue — the last
/// group is exempt) and no `Break` lingers elsewhere.
pub fn matchable(cs: &[Groupe]) -> bool {
    cs.iter().enumerate().all(|(i, (_, _, b))| {
        let closed = matches!(b.last().map(|x| tag(x)),
            Some("Break" | "Return" | "Raise" | "Continue"));
        (b.is_empty() || closed || i + 1 == cs.len())
            && !b[..b.len().saturating_sub(1)]
                .iter()
                .any(|x| tag(x) == "Break")
    })
}

/// `Match` — or-pattern `PO` for grouped empty cases,
/// `break` final retiré.
pub fn emit_match(subj: Json, mut cs: Vec<Groupe>) -> Json {
    let arms = cs
        .iter_mut()
        .map(|(pats, def, body)| {
            let mut ps: Vec<Json> = pats
                .drain(..)
                .map(|v| obj("PV", &[("e", v)]))
                .collect();
            if *def {
                ps.push(obj("PA", &[("n", js("_"))]));
            }
            if matches!(body.last().map(|x| tag(x)), Some("Break")) {
                body.pop();
            }
            let pat = if ps.len() == 1 {
                ps.pop().unwrap()
            } else {
                obj("PO", &[("ps", Json::Arr(ps))])
            };
            Json::Arr(vec![pat, Json::Null, Json::Arr(std::mem::take(body))])
        })
        .collect();
    obj("Match", &[("subj", subj), ("cs", Json::Arr(arms))])
}
