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
        "If" => {
            // Chaîne if/elif…/else : l'`ore` d'un elif peut être un
            // autre elif (récurse) ou le else final.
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
        "JImport" => {
            let (m, a) = (s(j, "m"), s(j, "as"));
            if a.is_empty() {
                out.push(format!("{pad}import \"{m}\""));
            } else {
                out.push(format!("{pad}import \"{m}\" as {a}"));
            }
            for nm in arr(j, "names") {
                if let Json::Arr(p) = nm {
                    if let (Some(Json::Str(src)), Some(Json::Str(dst))) =
                        (p.first(), p.get(1))
                    {
                        out.push(format!("{pad}{dst} = {a}.{src}"));
                    }
                }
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
                let (p, xg) = super::pat::pat(&c[0])?;
                // La garde d'un pattern de classe se fusionne avec
                // la garde du case (`and` — l'ordre est préservé :
                // checks du pattern d'abord).
                let g = match (&c[1], xg) {
                    (Json::Null, None) => String::new(),
                    (Json::Null, Some(x)) => format!(" if {x}"),
                    (g, None) => format!(" if {}", expr(g)?),
                    (g, Some(x)) => format!(" if ({x}) and ({})", expr(g)?),
                };
                out.push(format!("{pad}{IND}case {p}{g}:"));
                body(&fake(&c[2]), d + 1, out)?;
            }
        }
        _ => return Ok(false),
    }
    let _ = tag(j);
    Ok(true)
}
