//! Statements Python tagués → lignes Juv indentées (`juv ingest`).
//! Bras rares (class/try/with/global/del) dans `stmt_extra.rs`.

use super::pyexpr::{arr, binop, expr, get, s, tag};
use juv_eval::json_parse::Json;

const IND: &str = "    ";

pub fn stmts(j: &Json, d: usize, out: &mut Vec<String>) -> Result<(), String> {
    for st in arr(j, "body") {
        stmt(st, d, out)?;
    }
    Ok(())
}

pub(super) fn body(j: &Json, d: usize, out: &mut Vec<String>) -> Result<(), String> {
    if arr(j, "body").is_empty() {
        out.push(format!("{}pass", IND.repeat(d + 1)));
        return Ok(());
    }
    stmts(j, d + 1, out)
}

pub(super) fn stmt(j: &Json, d: usize, out: &mut Vec<String>) -> Result<(), String> {
    let pad = IND.repeat(d);
    match tag(j) {
        "Fn" => {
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
            body(j, d, out)?;
        }
        "Return" => match get(j, "v") {
            Some(v) if !matches!(v, Json::Null) => {
                out.push(format!("{pad}return {}", expr(v)?))
            }
            _ => out.push(format!("{pad}return")),
        },
        "Assign" => {
            let tgs: Result<Vec<String>, String> = arr(j, "tg").iter().map(expr).collect();
            out.push(format!(
                "{pad}{} = {}",
                tgs?.join(", "),
                expr(get(j, "v").unwrap())?
            ));
        }
        "Aug" => out.push(format!(
            "{pad}{} {}= {}",
            expr(get(j, "tg").unwrap())?,
            binop(s(j, "op"))?,
            expr(get(j, "v").unwrap())?
        )),
        "ExprStmt" => {
            let v = get(j, "v").unwrap();
            match tag(v) {
                "Yield" => {
                    out.push(format!("{pad}yield {}", expr(get(v, "v").unwrap())?))
                }
                "YieldFrom" => {
                    out.push(format!("{pad}for _y in {}:", expr(get(v, "v").unwrap())?));
                    out.push(format!("{pad}{IND}yield _y"));
                }
                _ => out.push(format!("{pad}{}", expr(v)?)),
            }
        }
        "If" => {
            // Chaîne if/elif…/else : l'`ore` d'un elif peut être un
            // autre elif (récurse) ou le else final.
            let mut cur = j;
            let mut kw = "if";
            loop {
                out.push(format!("{pad}{kw} {}:", expr(get(cur, "test").unwrap())?));
                body(cur, d, out)?;
                let ore = arr(cur, "ore");
                if ore.len() == 1 && tag(&ore[0]) == "If" {
                    cur = &ore[0];
                    kw = "elif";
                } else {
                    if !ore.is_empty() {
                        out.push(format!("{pad}else:"));
                        for st in ore {
                            stmt(st, d + 1, out)?;
                        }
                    }
                    break;
                }
            }
        }
        "While" => {
            out.push(format!("{pad}while {}:", expr(get(j, "test").unwrap())?));
            body(j, d, out)?;
            if !arr(j, "ore").is_empty() {
                eprintln!("ingest : while..else ignoré");
            }
        }
        "For" => {
            out.push(format!(
                "{pad}for {} in {}:",
                expr(get(j, "tg").unwrap())?,
                expr(get(j, "it").unwrap())?
            ));
            body(j, d, out)?;
            if !arr(j, "ore").is_empty() {
                eprintln!("ingest : for..else ignoré");
            }
        }
        "Break" | "Continue" | "Pass" => out.push(format!("{pad}{}", tag(j).to_lowercase())),
        "Raise" | "Assert" => {
            let k = if tag(j) == "Raise" { "v" } else { "test" };
            out.push(format!(
                "{pad}{} {}",
                tag(j).to_lowercase(),
                expr(get(j, k).unwrap())?
            ))
        }
        "Import" => {
            eprintln!("ingest : import ignoré");
            out.push(format!("{pad}# import ignoré (X1 v0)"));
        }
        k => {
            if !super::stmt_extra::extra(k, j, d, out)? {
                return Err(format!("statement Python non supporté : {k}"));
            }
        }
    }
    Ok(())
}
