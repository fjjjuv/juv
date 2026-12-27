//! Statements Python tagués → lignes Juv indentées (`juv ingest`).
//! Rare arms (class/try/with/global/del) in `stmt_extra.rs`.

use super::pyexpr::{arr, expr, get, s, tag};
use super::pyexpr2::{binop, tgt};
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
            // `tgt` (not `expr`): `[a, b]` targets lose
            // their brackets — the Juv parser wants `a, b = v`.
            let tgs: Result<Vec<String>, String> = arr(j, "tg").iter().map(tgt).collect();
            out.push(format!("{pad}{} = {}", tgs?.join(", "), expr(get(j, "v").unwrap())?));
        }
        // Pas de `<<`/`>>`/`&`/`|`/`^` en Juv → `t = bf(t, v)`.
        "Aug" => {
            let (t, v) = (
                expr(get(j, "tg").unwrap())?,
                expr(get(j, "v").unwrap())?,
            );
            let bf = match s(j, "op") {
                "LShift" => "shl", "RShift" => "shr", "URShift" => "ushr",
                "BitOr" => "bor", "BitAnd" => "band", "BitXor" => "bxor",
                _ => "",
            };
            out.push(if bf.is_empty() {
                format!("{pad}{t} {}= {v}", binop(s(j, "op"))?)
            } else {
                format!("{pad}{t} = {bf}({t}, {v})")
            });
        }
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
        "While" => {
            out.push(format!("{pad}while {}:", expr(get(j, "test").unwrap())?));
            body(j, d, out)?;
            if !arr(j, "ore").is_empty() {
                eprintln!("{}", juv_rt::terr!("ingest: while..else skipped", "ingest : while..else ignoré"));
            }
        }
        "For" => {
            // `for a, b in`: Juv refuses brackets (`pyexpr2::tgt`).
            let tgs = super::pyexpr2::tgt(get(j, "tg").unwrap())?;
            out.push(format!("{pad}for {tgs} in {}:", expr(get(j, "it").unwrap())?));
            body(j, d, out)?;
            if !arr(j, "ore").is_empty() {
                eprintln!("{}", juv_rt::terr!("ingest: for..else skipped", "ingest : for..else ignoré"));
            }
        }
        "Break" | "Continue" | "Pass" => out.push(format!("{pad}{}", tag(j).to_lowercase())),
        "Raise" | "Assert" => {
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
        }
        "Import" => {
            let ms: Vec<String> = arr(j, "mods")
                .iter()
                .filter_map(|m| match m {
                    Json::Str(x) => Some(x.clone()),
                    _ => None,
                })
                .collect();
            out.push(format!("{pad}# import {}", ms.join(", ")));
        }

        k => {
            if !super::stmt_extra::extra(k, j, d, out)? {
                return Err(juv_rt::terr!("unsupported Python statement: {k}", "statement Python non supporté : {k}"));
            }
        }
    }
    Ok(())
}
