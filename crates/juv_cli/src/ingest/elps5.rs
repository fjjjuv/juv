//! `fn` Elixir → `Lambda` (extraite `elps4`, ≤150) :
//! `fn pats -> e ; … end` — 1 clause params noms seulement.

use super::jsj::*;
use super::elp::P;
use juv_eval::json_parse::Json;

/// `fn pats -> e ; … end` → `Lambda`. `pats` : `x` ou `(a, b)` ;
/// multi-clause / patterns → v0 error.
pub fn fn_(p: &mut P) -> Result<Json, String> {
    let mut cs: Vec<(Vec<Json>, Vec<Json>)> = vec![];
    loop {
        p.semi();
        if p.kw("end") {
            p.i += 1;
            break;
        }
        let mut pats = vec![];
        if p.at_p(b'(') {
            p.i += 1;
            p.nl();
            while !p.at_p(b')') {
                pats.push(super::elpe::expr(p, 0)?);
                p.nl();
                if !p.at_op(",") {
                    break;
                }
                p.i += 1;
                p.nl();
            }
            p.p(b')')?;
        } else {
            pats.push(super::elpe::expr(p, 0)?);
        }
        p.nl();
        p.op("->")?;
        let mut body = vec![];
        loop {
            p.semi();
            if p.at_end() {
                break;
            }
            // Clause suivante ? `pats ->` en lookahead.
            let save = p.i;
            if super::elpe::expr(p, 0).is_ok() && p.at_op("->") {
                p.i = save;
                break;
            }
            p.i = save;
            body.extend(super::elpb::stmt(p)?);
            p.semi();
            if p.at_end() {
                break;
            }
        }
        cs.push((pats, body));
        p.semi();
    }
    if cs.len() != 1 {
        return Err(juv_rt::terr!("`fn` multi-clauses not supported (v0)", "`fn` multi-clauses non supporté (v0)"));
    }
    let (pats, mut body) = cs.pop().unwrap();
    super::elps4::tailify(&mut body);
    let args: Vec<Json> = pats
        .iter()
        .map(|x| {
            use super::pyexpr::{s, tag};
            if tag(x) == "Name" {
                js(s(x, "id"))
            } else {
                js("_")
            }
        })
        .collect();
    let v = match body.last() {
        Some(l) => super::pyexpr::get(l, "v")
            .cloned()
            .unwrap_or(Json::Null),
        _ => Json::Null,
    };
    Ok(obj("Lambda", &[("args", Json::Arr(args)), ("v", v)]))
}
