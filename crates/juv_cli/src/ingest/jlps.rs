//! Statements Julia (T3) : `function` (long + court `f(x)=e`),
//! `if/elseif/else`, `while`, `for i in e`, `let`, `try`,
//! `struct` (champs → `class` + `init`).

use super::jlp::P;
use super::jlpb::{block, ident};
use super::jsj::*;
use super::jsl::T;
use juv_eval::json_parse::Json;

/// `if c … elseif c … else … end` — elifs chained by `ore`
/// (forme de `stmt.rs` : `ore:[elif]` ou else-stmts).
pub fn if_(p: &mut P) -> Result<Vec<Json>, String> {
    let c = super::jlpe::expr(p, 0)?;
    let body = block(p)?;
    let mut elifs: Vec<Json> = vec![];
    let mut els: Vec<Json> = vec![];
    while p.kw("elseif") {
        p.i += 1;
        let c = super::jlpe::expr(p, 0)?;
        let b = block(p)?;
        elifs.push(obj("If", &[("test", c), ("body", Json::Arr(b)),
            ("ore", Json::Arr(vec![]))]));
    }
    if p.kw("else") {
        p.i += 1;
        els = block(p)?;
    }
    p.i += 1; // `end`
    // Chain: ore(elif_n)=[elif_{n+1}]; the last ore=els.
    let mut ore = Json::Arr(els);
    for e in elifs.into_iter().rev() {
        let Json::Obj(mut m) = e else { unreachable!() };
        m.insert("ore".into(), ore);
        ore = Json::Obj(m);
    }
    let ore = match ore {
        Json::Arr(v) => v,
        Json::Obj(m) => vec![Json::Obj(m)],
        _ => vec![],
    };
    Ok(vec![obj("If", &[("test", c), ("body", Json::Arr(body)),
        ("ore", Json::Arr(ore))])])
}

/// `T`/`T{…}`/`T<:…` after `::` — erased (v0 without types).
pub(super) fn skip_ty(p: &mut P) {
    if p.at_p(b'{') {
        let _ = skip_bal(p, b'{');
        return;
    }
    let _ = ident(p);
    if p.at_p(b'{') {
        let _ = skip_bal(p, b'{');
    }
}

/// Saute un bloc `{…}`/`(…)`/`[…]` équilibré (params de type).
pub(super) fn skip_bal(p: &mut P, o: u8) -> Result<(), String> {
    let c = match o {
        b'{' => b'}',
        b'(' => b')',
        b'[' => b']',
        _ => b'}',
    };
    let mut d = 0;
    loop {
        match p.bump() {
            T::P(x) if x == o => d += 1,
            T::P(x) if x == c => {
                d -= 1;
                if d == 0 {
                    return Ok(());
                }
            }
            T::Eof => return Err(juv_rt::terr!("unclosed block", "bloc non fermé")),
            _ => {}
        }
    }
}
