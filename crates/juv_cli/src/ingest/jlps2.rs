//! Statements Julia (T3) — `while`/`for`/`let`/`try`/`struct`
//! (extraits de `jlps`, ≤150).

use super::jlp::P;
use super::jlpb::{block, ident};
use super::jsj::*;
use super::jsl::T;
use juv_eval::json_parse::Json;

/// `while c … end`.
pub fn while_(p: &mut P) -> Result<Vec<Json>, String> {
    let c = super::jlpe::expr(p, 0)?;
    let body = block(p)?;
    p.i += 1; // `end`
    Ok(vec![obj("While", &[("test", c), ("body", Json::Arr(body)),
        ("ore", Json::Arr(vec![]))])])
}

/// `for v in e … end` — `for a in x, b in y` → boucles
/// nested (Julia = cartesian product, same order).
pub fn for_(p: &mut P) -> Result<Vec<Json>, String> {
    let mut loops = vec![];
    loop {
        let v = pat(p)?;
        if !p.kw("in") {
            return Err(juv_rt::terr!("`for … in` expected", "`for … in` attendu"));
        }
        p.i += 1;
        let it = super::jlpe::expr(p, 0)?;
        loops.push((v, it));
        if p.at_op(",") {
            p.i += 1;
        } else {
            break;
        }
    }
    let mut body = block(p)?;
    p.i += 1; // `end`
    for (v, it) in loops.into_iter().rev() {
        body = vec![obj("For", &[("tg", v), ("it", it),
            ("body", Json::Arr(body)), ("ore", Json::Arr(vec![]))])];
    }
    Ok(body)
}

/// Cible de boucle : `v` ou `(a, b)`/`a, b` → `List` (dépaqué).
pub(super) fn pat(p: &mut P) -> Result<Json, String> {
    let paren = p.at_p(b'(');
    if paren {
        p.i += 1;
    }
    let mut vs = vec![super::jlpe::expr(p, 0)?];
    while p.at_op(",") {
        p.i += 1;
        vs.push(super::jlpe::expr(p, 0)?);
    }
    if paren {
        p.p(b')')?;
    }
    Ok(if vs.len() == 1 {
        vs.pop().unwrap()
    } else {
        obj("List", &[("elts", Json::Arr(vs))])
    })
}

/// `let a=1, b=2 … end` → assigns + corps aplatis.
pub fn let_(p: &mut P) -> Result<Vec<Json>, String> {
    let mut out = vec![];
    loop {
        p.nl();
        if p.kw("end") || matches!(p.peek(), T::Nl) {
            break;
        }
        let n = ident(p)?;
        let v = if p.at_op("=") {
            p.i += 1;
            super::jlpe::expr(p, 0)?
        } else {
            obj("Const", &[("v", Json::Null)])
        };
        out.push(obj("Assign", &[("tg", Json::Arr(vec![name(&n)])), ("v", v)]));
        if p.at_op(",") {
            p.i += 1;
        } else {
            break;
        }
    }
    out.extend(block(p)?);
    p.i += 1; // `end`
    Ok(out)
}

/// `try b catch [e] h finally f end` → `Try` (`hs` = paires
/// `(ty|null, nom|null, corps)` — `catch e` → name `e`).
pub fn try_(p: &mut P) -> Result<Vec<Json>, String> {
    let body = block(p)?;
    let mut hs = vec![];
    if p.kw("catch") {
        p.i += 1;
        let n = if !p.at_end() && !matches!(p.peek(), T::Nl) && !p.at_op(";") {
            ident(p).ok()
        } else {
            None
        };
        let hb = block(p)?;
        hs.push(Json::Arr(vec![
            Json::Null,
            n.map(|s| js(&s)).unwrap_or(Json::Null),
            Json::Arr(hb),
        ]));
    }
    let mut fin = vec![];
    if p.kw("finally") {
        p.i += 1;
        fin = block(p)?;
    }
    p.i += 1; // `end`
    Ok(vec![obj("Try", &[("body", Json::Arr(body)), ("hs", Json::Arr(hs)),
        ("ore", Json::Arr(vec![])), ("fin", Json::Arr(fin))])])
}
