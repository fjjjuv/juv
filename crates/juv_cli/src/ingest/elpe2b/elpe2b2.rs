//! `interp` — interpolation `"...#{e}…"` → concat `str`.
//! Extrait de `elpe2b.rs` (règle ≤150 lignes) — ré-exporté là-bas.

use super::super::jsj::*;
use juv_eval::json_parse::Json;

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
        let mut q = super::super::elp::P {
            t: super::super::elx::lex(inner)?,
            i: 0,
            mods: mods.to_vec(),
        };
        parts.push(call(name("str"),
            vec![super::super::elpe::expr(&mut q, 0)?]));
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
