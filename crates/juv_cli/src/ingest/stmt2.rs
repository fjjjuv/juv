//! Statements Python tagués (suite de `stmt.rs`) : `def` et
//! `raise`/`assert`.

use super::pyexpr::{arr, expr, get, s, tag};
use super::stmt::body;
use juv_eval::json_parse::Json;

const IND: &str = "    ";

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
    // dunders Python → conventions Juv (`init`, `str`)
    let nm = match s(j, "name") {
        "__init__" => "init",
        "__str__" | "__repr__" => "str",
        n => n,
    };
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
