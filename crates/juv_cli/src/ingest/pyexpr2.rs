//! Expressions rares de `juv ingest` : compréhensions, lambda,
//! `*args`, littéral set. (`fstr`/`dict`/`boolop` → `pyexpr3`.)

use super::pyexpr::{arr, expr, get, tag};
use juv_eval::json_parse::Json;

pub fn binop(op: &str) -> Result<&'static str, String> {
    Ok(match op {
        "Add" => "+", "Sub" => "-", "Mult" => "*", "Div" => "/",
        "FloorDiv" => "//", "Mod" => "%", "Pow" => "**",
        // Bitwise/shift → builtins (`pyexpr` BinOp + `stmt` Aug).
        other => return Err(juv_rt::terr!("unsupported Python op: {other}", "op Python non supporté : {other}")),
    })
}

pub fn cmp(op: &str) -> Result<&'static str, String> {
    Ok(match op {
        "Eq" => "==", "NotEq" => "!=", "Lt" => "<", "LtE" => "<=",
        "Gt" => ">", "GtE" => ">=", "In" => "in", "NotIn" => "not in",
        "Is" => "is", "IsNot" => "is not",
        other => return Err(juv_rt::terr!("unsupported comparator: {other}", "comparateur non supporté : {other}")),
    })
}

/// Protects a postfix operand (`.attr`, `[i]`) with parens
/// if it isn't already a safe atom.
pub fn atom(j: &Json) -> Result<String, String> {
    let e = expr(j)?;
    Ok(match tag(j) {
        "Name" | "Const" | "Attr" | "Sub" | "Call" | "List" | "Dict" | "FStr" => e,
        _ => format!("({e})"),
    })
}

/// `for` target: a `List` emits without brackets — Juv wants
/// `for a, b in`, not `for [a, b] in` (for + comprehension).
pub fn tgt(j: &Json) -> Result<String, String> {
    if tag(j) == "List" {
        let ps: Result<Vec<String>, String> =
            arr(j, "elts").iter().map(expr).collect();
        ps.map(|v| v.join(", "))
    } else {
        expr(j)
    }
}

/// `Some(e)` = emitted; `None` = unknown tag (caller errors).
pub(super) fn expr_ex(k: &str, j: &Json) -> Result<Option<String>, String> {
    Ok(Some(match k {
        "Comp" | "DComp" => {
            let gs = arr(j, "gs");
            if gs.len() != 1 {
                return Err(juv_rt::terr!("multi-for comprehension not supported", "compréhension multi-for non supportée"));
            }
            let Json::Arr(g) = &gs[0] else { return Err("gen".into()) };
            let (tg, it) = (tgt(&g[0])?, expr(&g[1])?);
            let ifs: Result<Vec<String>, String> = match &g[2] {
                Json::Arr(v) => v.iter().map(expr).collect(),
                _ => Ok(Vec::new()),
            };
            let cond = ifs?.join(" and ");
            // set-comp → `set([…])` : juv n'a pas de `{e for}` ;
            // dict-comp `{k: v for}` et list-comp `[e for]` natifs.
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
                ("set([", "])", expr(get(j, "e").unwrap())?)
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
