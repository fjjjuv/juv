//! `receive`/`try`/`with` Elixir (extraits `elps6`, ≤150) —
//! `receive`→1re clause (mailbox non simulée), `try`→`Try`
//! (rescue/catch/else/after→handlers), `with`→assigns+corps.

use super::jsj::*;
use super::jsl::T;
use super::elp::P;
use juv_eval::json_parse::Json;

// `receive` : `elps6.rs`.

/// `try do … rescue -> … after … end` → `Try` ; `catch`/`else`
/// fusionnés v0 (handlers = `[rescue…, after]`).
pub fn try_stmt(p: &mut P) -> Result<Vec<Json>, String> {
    p.nl();
    if p.kw("do") {
        p.i += 1;
    }
    let body = super::elpb::block(p, true)?;
    p.nl();
    // `hs` = `[type, nom, corps]` ; `after` → `fin` (finally).
    let mut handlers = vec![];
    let mut fin = vec![];
    loop {
        p.semi();
        if p.kw("rescue") || p.kw("catch") || p.kw("else") {
            p.i += 1;
            while !p.at_op("->") && !p.at_end()
                && !matches!(p.peek(), T::Eof)
            {
                p.i += 1;
            }
            if p.at_op("->") {
                p.i += 1;
            }
            let hb = super::elpb::block(p, true)?;
            handlers.push(Json::Arr(vec![
                Json::Null, Json::Null, Json::Arr(hb)]));
        } else if p.kw("after") {
            p.i += 1;
            fin = super::elpb::block(p, true)?;
        } else {
            break;
        }
    }
    if p.kw("end") {
        p.i += 1;
    }
    if handlers.is_empty() && fin.is_empty() {
        handlers.push(Json::Arr(vec![Json::Null, Json::Null,
            Json::Arr(vec![obj("Pass", &[])])]));
    }
    Ok(vec![obj("Try", &[
        ("body", Json::Arr(body)),
        ("hs", Json::Arr(handlers)),
        ("ore", Json::Arr(vec![])),
        ("fin", Json::Arr(fin)),
    ])])
}

/// `try` en expr → `none` (v0 — valeur non supportée).
pub fn try_expr(p: &mut P) -> Result<Json, String> {
    let _ = try_stmt(p)?;
    Ok(obj("Const", &[("v", Json::Null)]))
}

/// `with` en EXPR : `[__walrus(p1,e1), …, corps][-1]` — les
/// `walrus` séquencent les binds, `Sub(-1)` = valeur du corps.
pub fn with_expr(p: &mut P) -> Result<Json, String> {
    let mut es = vec![];
    loop {
        p.nl();
        if p.kw("do") {
            break;
        }
        let tg = super::elpe::expr(p, 0)?;
        p.nl();
        if p.at_op("<-") {
            p.i += 1;
            let v = super::elpe::expr(p, 0)?;
            let n = match super::pyexpr::tag(&tg) {
                "Name" => super::pyexpr::s(&tg, "id"),
                _ => return Err("`with` expr : pattern nom (v0)".into()),
            };
            es.push(obj("Walrus",
                &[("n", js(&n)), ("v", v)]));
        }
        p.nl();
        if !p.at_op(",") {
            break;
        }
        p.i += 1;
    }
    let b = super::elpb::do_block(p)?;
    p.nl();
    if p.kw("end") {
        p.i += 1;
    }
    let v = match b.last() {
        Some(l) => super::pyexpr::get(l, "v")
            .cloned()
            .unwrap_or(Json::Null),
        _ => Json::Null,
    };
    es.push(v);
    Ok(obj("Sub", &[
        ("v", obj("List", &[("elts", Json::Arr(es))])),
        ("s", obj("UnOp", &[("op", js("USub")),
            ("v", obj("Const", &[("v", jn(1.0))]))])),
    ]))
}

/// `with p1 <- e1, … do … end` → assigns + corps (matches non
/// vérifiées — divergence v0 documentée).
pub fn with_stmt(p: &mut P) -> Result<Vec<Json>, String> {
    let mut out = vec![];
    loop {
        p.nl();
        if p.kw("do") {
            break;
        }
        let tg = super::elpe::expr(p, 0)?;
        p.nl();
        if p.at_op("<-") {
            p.i += 1;
            let v = super::elpe::expr(p, 0)?;
            out.extend(super::elpe::setter(tg, v)?);
        }
        p.nl();
        if !p.at_op(",") {
            break;
        }
        p.i += 1;
    }
    let mut b = super::elpb::do_block(p)?;
    p.nl();
    if p.kw("end") {
        p.i += 1;
    }
    out.append(&mut b); // stmt — pas de tailify
    Ok(out)
}
