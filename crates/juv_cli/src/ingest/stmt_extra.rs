//! Bras statements rares de `juv ingest` : class/try/with/global/del.

use super::pyexpr::{arr, expr, get, s, tag};
use super::stmt::{body, stmt};
use juv_eval::json_parse::Json;
use std::collections::BTreeMap;

const IND: &str = "    ";

/// `true` = tag géré. `try`/`with` fabriquent un faux nœud `{"body"}`
/// pour réutiliser `body` (leurs sous-corps sont en champs nommés).
pub(super) fn extra(
    k: &str,
    j: &Json,
    d: usize,
    out: &mut Vec<String>,
) -> Result<bool, String> {
    let pad = IND.repeat(d);
    let fake = |v: &Json| {
        Json::Obj(BTreeMap::from([("body".to_string(), v.clone())]))
    };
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
                eprintln!("ingest : try..else ignoré");
            }
            if !arr(j, "fin").is_empty() {
                out.push(format!("{pad}finally:"));
                body(&fake(get(j, "fin").unwrap()), d, out)?;
            }
        }
        "Global" => {
            for n in arr(j, "names") {
                if let Json::Str(n) = n {
                    out.push(format!("{pad}global {n}"));
                }
            }
        }
        "Del" => {
            for t in arr(j, "tg") {
                out.push(format!("{pad}del {}", expr(t)?));
            }
        }
        "With" => {
            for it in arr(j, "items") {
                let Json::Arr(it) = it else { continue };
                out.push(match &it[1] {
                    Json::Null => format!("{pad}with {}:", expr(&it[0])?),
                    v => format!("{pad}with {} as {}:", expr(&it[0])?, expr(v)?),
                });
                let b = Json::Obj(BTreeMap::from([(
                    "body".to_string(),
                    get(j, "body").unwrap().clone(),
                )]));
                for st in arr(&b, "body") {
                    stmt(st, d + 1, out)?;
                }
            }
        }
        "Match" => {
            out.push(format!("{pad}match {}:", expr(get(j, "subj").unwrap())?));
            for c in arr(j, "cs") {
                let Json::Arr(c) = c else { continue };
                let g = match &c[1] {
                    Json::Null => String::new(),
                    g => format!(" if {}", expr(g)?),
                };
                out.push(format!("{pad}{IND}case {}{g}:", pat(&c[0])?));
                body(&fake(&c[2]), d + 1, out)?;
            }
        }
        _ => return Ok(false),
    }
    let _ = tag(j);
    Ok(true)
}

/// Pattern Python tagué → pattern Juv (`case`).
fn pat(j: &Json) -> Result<String, String> {
    Ok(match tag(j) {
        "PV" => expr(get(j, "e").unwrap())?,
        "PA" => s(j, "n").to_string(),
        "PS" => format!(
            "[{}]",
            arr(j, "ps")
                .iter()
                .map(pat)
                .collect::<Result<Vec<_>, _>>()?
                .join(", ")
        ),
        "PO" => arr(j, "ps")
            .iter()
            .map(pat)
            .collect::<Result<Vec<_>, _>>()?
            .join(", "),
        // `[a, *rest]` (MatchStar) / `{"k": p}` (MatchMapping)
        "PStar" => format!("*{}", s(j, "n")),
        "PM" => {
            let mut ps = Vec::new();
            for (i, v) in arr(j, "ps").iter().enumerate() {
                ps.push(format!("{}: {}", expr(&arr(j, "ks")[i])?, pat(v)?));
            }
            format!("{{{}}}", ps.join(", "))
        }
        k => return Err(format!("pattern Python non supporté : {k}")),
    })
}
