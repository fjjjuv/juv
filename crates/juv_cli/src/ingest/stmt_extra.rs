//! Bras statements rares de `juv ingest` : class/try/with/global/del.

use super::pyexpr::{arr, expr, get, s, tag};
use super::stmt::body;
use juv_eval::json_parse::Json;
use std::collections::BTreeMap;

const IND: &str = "    ";

/// `try`/`with`/`match` build a fake `{"body"}` node to reuse
/// `body` (their sub-bodies are in named fields).
pub(super) fn fake(v: &Json) -> Json {
    Json::Obj(BTreeMap::from([("body".to_string(), v.clone())]))
}

/// `true` = handled tag.
pub(super) fn extra(
    k: &str,
    j: &Json,
    d: usize,
    out: &mut Vec<String>,
) -> Result<bool, String> {
    let pad = IND.repeat(d);
    match k {
        "Class" => {
            for dc in arr(j, "decs") {
                out.push(format!("{pad}@{}", expr(dc)?));
            }
            let bs: Result<Vec<String>, String> = arr(j, "bases").iter().map(expr).collect();
            let bs = bs?;
            if bs.is_empty() {
                out.push(format!("{pad}class {}:", s(j, "name")));
            } else {
                out.push(format!("{pad}class {}({}):", s(j, "name"), bs.join(", ")));
            }
            body(j, d, out)?;
        }
        "Try" => {
            out.push(format!("{pad}try:"));
            body(j, d, out)?;
            for h in arr(j, "hs") {
                let Json::Arr(h) = h else { continue };
                let head = match (&h[0], &h[1]) {
                    (Json::Null, Json::Null) => "except:".into(),
                    (Json::Null, Json::Str(n)) => format!("except {n}:"),
                    (t, Json::Null) => format!("except {}:", expr(t)?),
                    (t, Json::Str(n)) => format!("except {} as {n}:", expr(t)?),
                    _ => continue,
                };
                out.push(format!("{pad}{head}"));
                body(&fake(&h[2]), d, out)?;
            }
            if !arr(j, "ore").is_empty() {
                eprintln!("{}", juv_rt::terr!("ingest: try..else skipped", "ingest : try..else ignoré"));
            }
            if !arr(j, "fin").is_empty() {
                out.push(format!("{pad}finally:"));
                body(&fake(get(j, "fin").unwrap()), d, out)?;
            }
        }
        "Global" | "Nonlocal" => {
            let kw = if k == "Nonlocal" { "nonlocal" } else { "global" };
            for n in arr(j, "names") {
                if let Json::Str(n) = n {
                    out.push(format!("{pad}{kw} {n}"));
                }
            }
        }
        "If" => {
            // if/elif…/else chain: an elif's `ore` may be
            // another elif (recurse) or the final else.
            let mut cur = j;
            let mut kw = "if";
            loop {
                out.push(format!("{pad}{kw} {}:", expr(get(cur, "test").unwrap())?));
                super::stmt::body(cur, d, out)?;
                let ore = arr(cur, "ore");
                if ore.len() == 1 && tag(&ore[0]) == "If" {
                    cur = &ore[0];
                    kw = "elif";
                } else {
                    if !ore.is_empty() {
                        out.push(format!("{pad}else:"));
                        for st in ore {
                            super::stmt::stmt(st, d + 1, out)?;
                        }
                    }
                    break;
                }
            }
        }
        "Del" => {
            for t in arr(j, "tg") {
                out.push(format!("{pad}del {}", expr(t)?));
            }
        }
        "JImport" => super::stmt_extra2::jimport(j, d, out)?,
        "With" => super::stmt_extra2::with_(j, d, out)?,
        "Match" => super::stmt_extra2::match_(j, d, out)?,
        _ => return Ok(false),
    }
    let _ = tag(j);
    Ok(true)
}
