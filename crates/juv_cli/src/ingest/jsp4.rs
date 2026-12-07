//! `try…catch…finally` → `Try` ; `switch` → `Match` (cases vides
//! consécutifs regroupés en `PO`, `default` → `PA "_"`, corps sans
//! `break`/`return`/`throw`/`continue` final → refus fallthrough).

use super::jse::expr;
use super::jsj::{js, obj, P};
use super::jsp::suite;
use super::jsl::T;
use super::pyexpr::tag;
use juv_eval::json_parse::Json;

/// `try {b} [catch (e) {h}] [finally {f}]` → Try ; le type de
/// l'exception est ignoré (`except e:` attrape tout — v0).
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
            let T::Id(n) = p.bump() else { return Err("catch (e) attendu".into()) };
            p.close(b')')?;
            Json::Str(n)
        } else {
            Json::Null
        };
        hs.push(Json::Arr(vec![
            Json::Null,
            nm,
            Json::Arr(suite(p)?),
        ]));
        p.nl();
    }
    let fin = if p.kw("finally") {
        p.i += 1;
        suite(p)?
    } else {
        vec![]
    };
    if hs.is_empty() && fin.is_empty() {
        return Err("try sans catch/finally".into());
    }
    Ok(obj(
        "Try",
        &[("body", Json::Arr(body)), ("hs", Json::Arr(hs)),
          ("ore", Json::Arr(vec![])), ("fin", Json::Arr(fin))],
    ))
}

/// `switch (e) { case v: s… ; default: s… }` → Match. Les cases
/// vides consécutifs fusionnent (`PO` or-pattern) ; un corps non
/// vide doit finir par break/return/throw/continue (fallthrough
/// refusé — le dernier `break` du corps est retiré).
pub fn switch_(p: &mut P) -> Result<Json, String> {
    p.i += 1;
    p.open(b'(')?;
    let subj = expr(p)?;
    p.close(b')')?;
    p.nl();
    p.p(b'{')?;
    let mut cs = vec![];
    let mut pending: Vec<Json> = vec![]; // pats de cases vides en attente
    loop {
        p.nl();
        if p.at_p(b'}') {
            p.i += 1;
            break;
        }
        if matches!(p.peek(), T::Eof) {
            return Err("'}' manquant".into());
        }
        if p.kw("case") {
            p.i += 1;
            let v = expr(p)?;
            p.op(":")?;
            pending.push(obj("PV", &[("e", v)]));
            continue;
        }
        if p.kw("default") {
            p.i += 1;
            p.op(":")?;
            pending.push(obj("PA", &[("n", js("_"))]));
            continue;
        }
        if pending.is_empty() {
            return Err("statement hors case/default".into());
        }
        // Corps du case : statements jusqu'au prochain case/default/}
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
            body.extend(super::jsp::suite(p)?);
            super::jsj2::boundary(p)?;
        }
        // `break` final retiré ; fallthrough refusé sauf en fin de
        // switch (le dernier case n'a pas besoin de `break`).
        let last_case = !p.kw("case") && !p.kw("default");
        if matches!(body.last(), Some(b) if tag(b) == "Break") {
            body.pop();
        } else if !body.is_empty() && !last_case {
            match body.last() {
                Some(b) if matches!(tag(b), "Return" | "Raise" | "Continue") => {}
                _ => return Err("switch : fallthrough non supporté v0".into()),
            }
        }
        let pat = if pending.len() == 1 {
            pending.pop().unwrap()
        } else {
            obj("PO", &[("ps", Json::Arr(std::mem::take(&mut pending)))])
        };
        cs.push(Json::Arr(vec![pat, Json::Null, Json::Arr(body)]));
    }
    if !pending.is_empty() {
        return Err("case vide en fin de switch".into());
    }
    Ok(obj("Match", &[("subj", subj), ("cs", Json::Arr(cs))]))
}

