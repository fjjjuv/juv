//! Statements Python tagués (suite de `stmt.rs`) : `def` et
//! `raise`/`assert`.

use super::pyexpr::{arr, expr, get, item, s, tag};
use super::stmt::body;
use juv_eval::json_parse::Json;

const IND: &str = "    ";

/// `from m import a, b as c` — lie chaque nom : module mappé →
/// builtin/valeur juv (`mapped_call`/`mapped_attr`) ; module
/// frère → `x = m.x` (`import "m.juv" as m` émis en tête par
/// `pyimp::check`). `*` ou nom non mappé → refus propre
/// (N48 : jamais de noms promis mais non liés).
pub(super) fn from_import(
    j: &Json,
    ms: &[String],
    pad: &str,
    out: &mut Vec<String>,
) -> Result<(), String> {
    let Some(m) = ms.first() else {
        return Err(juv_rt::terr!(
            "ingest: `from … import` needs a module (relative imports unsupported)",
            "ingest : `from … import` exige un module (imports relatifs non supportés)"));
    };
    for it in arr(j, "names") {
        let Json::Arr(p) = it else { continue };
        if p.is_empty() {
            continue;
        }
        let n = item(&p[0]).to_string();
        let alias = p.get(1).and_then(|a| match a {
            Json::Str(x) => Some(x.clone()),
            _ => None,
        });
        if n == "*" {
            return Err(juv_rt::terr!(
                "ingest: `from {m} import *` unsupported (v0)",
                "ingest : `from {m} import *` non supporté (v0)"));
        }
        let tgt = alias.unwrap_or_else(|| n.clone());
        if super::pyimp::mapped(m) {
            let full = format!("{m}.{n}");
            let rhs = super::pyexpr4::mapped_call(&full)
                .or_else(|| super::pyexpr4::mapped_attr(&full))
                .filter(|r| *r != full)
                .ok_or_else(|| juv_rt::terr!(
                    "ingest: `from {m} import {n}` unsupported — no juv equivalent (v0)",
                    "ingest : `from {m} import {n}` non supporté — pas d'équivalent juv (v0)"))?;
            out.push(format!("{pad}{tgt} = {rhs}"));
        } else {
            out.push(format!("{pad}{tgt} = {m}.{n}"));
        }
    }
    Ok(())
}

/// `def nm(args=defs, *star, **kw):` — dunders Python →
/// conventions Juv (`init`, `str`).
pub(super) fn fndef(j: &Json, d: usize, out: &mut Vec<String>) -> Result<(), String> {
    let pad = IND.repeat(d);
    let defs = arr(j, "defs");
    let names: Vec<String> = arr(j, "args")
        .iter()
        .filter_map(|a| if let Json::Str(s) = a { Some(s.clone()) } else { None })
        .collect();
    let ps: Result<Vec<String>, String> = names
        .iter()
        .enumerate()
        .map(|(i, n)| {
            Ok(if i >= names.len() - defs.len() {
                format!("{n}={}", expr(&defs[i - (names.len() - defs.len())])?)
            } else {
                n.clone()
            })
        })
        .collect();
    let mut ps = ps?;
    if let Json::Str(st) = get(j, "star").unwrap_or(&Json::Null) {
        ps.push(format!("*{st}"));
    }
    if let Json::Str(kw) = get(j, "kw").unwrap_or(&Json::Null) {
        ps.push(format!("**{kw}"));
    }
    // dunders Python → conventions Juv (`init`, `str`, `len`…)
    let nm = super::pydunder::name(s(j, "name")).unwrap_or_else(|| s(j, "name"));
    for dc in arr(j, "decs") {
        out.push(format!("{pad}@{}", expr(dc)?));
    }
    out.push(format!("{pad}def {nm}({}):", ps.join(", ")));
    body(j, d, out)
}

/// `raise`/`assert` — `raise ValueError("bad")` → `raise "bad"`
/// (pas de classes d'exception en juv, B33).
pub(super) fn raise_assert(j: &Json, d: usize, out: &mut Vec<String>) -> Result<(), String> {
    let pad = IND.repeat(d);
    let k = if tag(j) == "Raise" { "v" } else { "test" };
    let v = get(j, k).unwrap();
    // `raise ValueError("bad")` → `raise "bad"` — les
    // classes d'exception n'existent pas en juv (B33) ;
    // sauf sentinelles internes `_Lb_*/_Lc_*` (labels JS,
    // réels objets catchés par `except _Lx:`).
    if tag(j) == "Raise" && tag(v) == "Call"
        && tag(get(v, "f").unwrap()) == "Name"
        && !s(get(v, "f").unwrap(), "id")
            .starts_with("_L")
    {
        let en = s(get(v, "f").unwrap(), "id");
        let a = arr(v, "a");
        if a.is_empty() {
            out.push(format!("{pad}raise \"{en}\""));
        } else {
            out.push(format!("{pad}raise {}", expr(&a[0])?));
        }
    } else {
        out.push(format!(
            "{pad}{} {}",
            tag(j).to_lowercase(),
            expr(v)?
        ));
    }
    Ok(())
}
