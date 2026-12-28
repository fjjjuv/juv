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
        "Fn" => super::stmt2::fndef(j, d, out)?,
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
        "Raise" | "Assert" => super::stmt2::raise_assert(j, d, out)?,
        "Import" => {
            let ms: Vec<String> = arr(j, "mods")
                .iter()
                .filter_map(|m| match m {
                    Json::Str(x) => Some(x.clone()),
                    _ => None,
                })
                .collect();
            if matches!(get(j, "from"), Some(Json::Bool(true))) {
                super::stmt2::from_import(j, &ms, &pad, out)?;
            } else {
                out.push(format!("{pad}# import {}", ms.join(", ")));
            }
        }

        k => {
            if !super::stmt_extra::extra(k, j, d, out)? {
                return Err(juv_rt::terr!("unsupported Python statement: {k}", "statement Python non supporté : {k}"));
            }
        }
    }
    Ok(())
}
