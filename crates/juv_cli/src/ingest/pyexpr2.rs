//! Expressions rares de `juv ingest` : compréhensions, lambda,
//! `*args`, littéral set.

use super::pyexpr::{arr, expr, get, tag};
use juv_eval::json_parse::Json;

/// `Some(e)` = émis ; `None` = tag inconnu (l'appelant erre).
pub(super) fn expr_ex(k: &str, j: &Json) -> Result<Option<String>, String> {
    Ok(Some(match k {
        "Comp" | "DComp" => {
            let gs = arr(j, "gs");
            if gs.len() != 1 {
                return Err("compréhension multi-for non supportée".into());
            }
            let Json::Arr(g) = &gs[0] else { return Err("gen".into()) };
            let (tg, it) = (expr(&g[0])?, expr(&g[1])?);
            let ifs: Result<Vec<String>, String> = match &g[2] {
                Json::Arr(v) => v.iter().map(expr).collect(),
                _ => Ok(Vec::new()),
            };
            let cond = ifs?.join(" and ");
            let (o, c, e) = if tag(j) == "DComp" {
                (
                    "{",
                    "}",
                    format!(
                        "{}: {}",
                        expr(get(j, "k").unwrap())?,
                        expr(get(j, "v").unwrap())?
                    ),
                )
            } else if matches!(get(j, "set"), Some(Json::Bool(true))) {
                ("{", "}", expr(get(j, "e").unwrap())?)
            } else {
                ("[", "]", expr(get(j, "e").unwrap())?)
            };
            let mut s = format!("{o}{e} for {tg} in {it}");
            if !cond.is_empty() {
                s += &format!(" if {cond}");
            }
            s + c
        }
        "Lambda" => {
            let ps: Vec<String> = arr(j, "args")
                .iter()
                .filter_map(|a| if let Json::Str(s) = a { Some(s.clone()) } else { None })
                .collect();
            format!("(lambda {}: {})", ps.join(", "), expr(get(j, "v").unwrap())?)
        }
        "Star" => format!("*{}", expr(get(j, "v").unwrap())?),
        "SetLit" => {
            let ps: Result<Vec<String>, String> = arr(j, "elts").iter().map(expr).collect();
            format!("{{{}}}", ps?.join(", "))
        }
        _ => return Ok(None),
    }))
}
