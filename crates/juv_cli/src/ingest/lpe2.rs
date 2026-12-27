//! Atomes Lua : `nil`/`true`/`false` → `Const`, `...` → `_va`,
//! `(e)`, `{…}` constructeur de table (positionnel → `List`,
//! `k=v`/`[e]=v` → `Dict`, mixte → `Dict` clés num 1..n — Lua
//! indexes from 1).

use super::jsj::{js, name, obj};
use super::jsl::T;
use super::lp::P;
use juv_eval::json_parse::Json;

pub(super) fn atom(p: &mut P) -> Result<Json, String> {
    p.nl();
    match p.bump() {
        T::Num(n) => Ok(obj("Const", &[("v", Json::Num(n))])),
        T::Str(s) => Ok(obj("Const", &[("v", Json::Str(s))])),
        T::Op("...") => Ok(name("_va")),
        T::Op("(") => {
            let e = super::lpe::expr(p, 0)?;
            p.op(")")?;
            Ok(e)
        }
        T::P(b'{') => table(p),
        T::Id(n) => Ok(match n.as_str() {
            "nil" => obj("Const", &[("v", Json::Null)]),
            "true" => obj("Const", &[("v", Json::Bool(true))]),
            "false" => obj("Const", &[("v", Json::Bool(false))]),
            // `function(a,b) return e end` → `Lambda` (B28,
            // comparateurs) ; corps multi-instructions → refus
            // (juv lambda = 1 expression).
            "function" => {
                let (a, _st, b) = super::lpf::body_end(p, false)?;
                let [one] = b.as_slice() else {
                    return Err(juv_rt::terr!("multi-statement anonymous function v0 — name it with `local f = function`", "fonction anonyme multi-instructions v0 — nommer via `local f = function`"));
                };
                if super::pyexpr::tag(one) != "Return" {
                    return Err(juv_rt::terr!("anonymous function without return v0 — name it with `local f = function`", "fonction anonyme sans return v0 — nommer via `local f = function`"));
                }
                let v = super::pyexpr::get(one, "v").cloned()
                    .unwrap_or(Json::Null);
                return Ok(obj("Lambda", &[("args", Json::Arr(
                    a.iter().map(|x| js(x)).collect())), ("v", v)]));
            }
            _ => name(&n),
        }),
        t => Err(juv_rt::terr!("expression expected, got {t:?}", "expression attendue, vu {t:?}")),
    }
}

/// `{v, k=v, [e]=v ; …}` — positionnels → `List` si seuls,
/// else `Dict` (numeric keys 1..n, Lua base).
pub(super) fn table(p: &mut P) -> Result<Json, String> {
    let (mut ks, mut vs, mut npos) = (vec![], vec![], 0usize);
    while !p.at_p(b'}') {
        p.nl();
        if p.at_p(b'[') {
            p.i += 1;
            let k = super::lpe::expr(p, 0)?;
            if !p.at_p(b']') {
                return Err(juv_rt::terr!("`]` expected (table key)", "`]` attendu (clé de table)"));
            }
            p.i += 1;
            p.op("=")?;
            ks.push(k);
            vs.push(super::lpe::expr(p, 0)?);
        } else if let T::Id(n) = p.peek().clone() {
            if matches!(p.t.get(p.i + 1), Some(T::Op("="))) {
                p.i += 2;
                ks.push(obj("Const", &[("v", Json::Str(n))]));
                vs.push(super::lpe::expr(p, 0)?);
            } else {
                npos += 1;
                ks.push(obj("Const", &[("v", Json::Num(npos as f64))]));
                vs.push(super::lpe::expr(p, 0)?);
            }
        } else {
            npos += 1;
            ks.push(obj("Const", &[("v", Json::Num(npos as f64))]));
            vs.push(super::lpe::expr(p, 0)?);
        }
        p.nl();
        if !p.at_op(",") && !p.at_op(";") {
            break;
        }
        p.i += 1;
    }
    if !p.at_p(b'}') {
        return Err(juv_rt::terr!("`}}` expected (table)", "`}}` attendu (table)"));
    }
    p.i += 1;
    // `{}` empty → `Dict` (the empty Lua table serves both roles;
    // `lget`/`lset` y restent cohérents). Positionnels seuls → `List`.
    Ok(if npos > 0 && ks.len() == npos {
        obj("List", &[("elts", Json::Arr(vs))])
    } else {
        obj("Dict", &[("ks", Json::Arr(ks)), ("vs", Json::Arr(vs))])
    })
}

/// `(a, b)` / `"s"` / `{…}` — Lua call forms.
pub(super) fn call_args(p: &mut P) -> Result<Vec<Json>, String> {
    if let T::Str(s) = p.peek().clone() {
        p.i += 1;
        return Ok(vec![obj("Const", &[("v", Json::Str(s))])]);
    }
    if p.at_p(b'{') {
        return Ok(vec![table(p)?]);
    }
    p.op("(")?;
    let mut a = vec![];
    p.nl();
    if !p.at_op(")") {
        loop {
            a.push(super::lpe::expr(p, 0)?);
            p.nl();
            if !p.at_op(",") {
                break;
            }
            p.i += 1;
        }
    }
    p.op(")")?;
    Ok(a)
}
