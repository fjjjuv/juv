//! Émission des expressions Juv pour `juv ingest` (X1) : arbre JSON
//! tagué (`pyast.rs`) → texte d'expression Juv parentésé.
//! Helpers d'accès JSON : `tag/get/arr/s`.

use juv_eval::json_parse::Json;

pub fn get<'a>(j: &'a Json, k: &str) -> Option<&'a Json> {
    if let Json::Obj(m) = j { m.get(k) } else { None }
}
pub fn tag(j: &Json) -> &str {
    match get(j, "t") {
        Some(Json::Str(s)) => s,
        _ => "?",
    }
}
pub fn arr<'a>(j: &'a Json, k: &str) -> &'a [Json] {
    match get(j, k) { Some(Json::Arr(a)) => a, _ => &[] }
}
pub fn s<'a>(j: &'a Json, k: &str) -> &'a str {
    match get(j, k) { Some(Json::Str(s)) => s, _ => "" }
}
fn item(j: &Json) -> &str {
    if let Json::Str(s) = j { s } else { "" }
}

pub fn binop(op: &str) -> Result<&'static str, String> {
    Ok(match op {
        "Add" => "+", "Sub" => "-", "Mult" => "*", "Div" => "/",
        "FloorDiv" => "//", "Mod" => "%", "Pow" => "**",
        "LShift" => "<<", "RShift" => ">>",
        "BitOr" => "|", "BitAnd" => "&", "BitXor" => "^",
        other => return Err(format!("op Python non supporté : {other}")),
    })
}

fn cmp(op: &str) -> Result<&'static str, String> {
    Ok(match op {
        "Eq" => "==", "NotEq" => "!=", "Lt" => "<", "LtE" => "<=",
        "Gt" => ">", "GtE" => ">=", "In" => "in", "NotIn" => "not in",
        "Is" => "is", "IsNot" => "is not",
        other => return Err(format!("comparateur non supporté : {other}")),
    })
}

/// Protège un opérande de postfixe (`.attr`, `[i]`) par des parens
/// si ce n'est pas déjà un atome sûr.
fn atom(j: &Json) -> Result<String, String> {
    let e = expr(j)?;
    Ok(match tag(j) {
        "Name" | "Const" | "Attr" | "Sub" | "Call" | "List" | "Dict" | "FStr" => e,
        _ => format!("({e})"),
    })
}

pub fn expr(j: &Json) -> Result<String, String> {
    Ok(match tag(j) {
        "None" | "Const" => match get(j, "v") {
            Some(Json::Null) | None => "none".into(),
            Some(Json::Bool(b)) => if *b { "true" } else { "false" }.into(),
            Some(Json::Num(n)) if n.fract() == 0.0 && n.abs() < 1e15 => format!("{n:.0}"),
            Some(Json::Num(n)) => format!("{n}"),
            Some(Json::Str(t)) => format!(
                "\"{}\"",
                t.replace('\\', "\\\\").replace('"', "\\\"").replace('\n', "\\n")
            ),
            _ => "none".into(),
        },
        "Name" => s(j, "id").to_string(),
        // `(x := v)` — runtime `__walrus` : lie dans le scope
        // courant, retourne v (lazy : seulement si évaluée).
        "Walrus" => format!(
            "__walrus(\"{}\", {})",
            s(j, "n"),
            expr(get(j, "v").unwrap())?
        ),
        "BinOp" => format!(
            "({} {} {})",
            expr(get(j, "l").unwrap())?,
            binop(s(j, "op"))?,
            expr(get(j, "r").unwrap())?
        ),
        "BoolOp" => {
            let op = if s(j, "op") == "And" { " and " } else { " or " };
            let ps: Result<Vec<String>, String> = arr(j, "vals").iter().map(expr).collect();
            format!("({})", ps?.join(op))
        }
        "UnOp" => match s(j, "op") {
            "USub" => format!("(-{})", expr(get(j, "v").unwrap())?),
            "UAdd" => expr(get(j, "v").unwrap())?,
            "Not" => format!("(not {})", expr(get(j, "v").unwrap())?),
            k => return Err(format!("op unaire non supporté : {k}")),
        },
        "Compare" => {
            let mut parts = vec![expr(get(j, "l").unwrap())?];
            for (i, c) in arr(j, "cs").iter().enumerate() {
                let op = cmp(item(&arr(j, "ops")[i]))?;
                let l = parts.pop().unwrap();
                parts.push(format!("({l} {op} {})", expr(c)?));
            }
            parts.join(" and ")
        }
        "Call" => {
            let mut ps: Vec<String> = Vec::new();
            for a in arr(j, "a") {
                ps.push(expr(a)?);
            }
            for kv in arr(j, "k") {
                if let Json::Arr(kv) = kv {
                    ps.push(format!("{}={}", item(&kv[0]), expr(&kv[1])?));
                }
            }
            format!("{}({})", expr(get(j, "f").unwrap())?, ps.join(", "))
        }
        "Attr" => format!("{}.{}", atom(get(j, "v").unwrap())?, s(j, "a")),
        "List" => {
            let ps: Result<Vec<String>, String> = arr(j, "elts").iter().map(expr).collect();
            format!("[{}]", ps?.join(", "))
        }
        "Dict" => {
            let mut ps = Vec::new();
            for (i, v) in arr(j, "vs").iter().enumerate() {
                match &arr(j, "ks")[i] {
                    Json::Null => return Err("dict ** non supporté".into()),
                    k => ps.push(format!("{}: {}", expr(k)?, expr(v)?)),
                }
            }
            format!("{{{}}}", ps.join(", "))
        }
        "Sub" => format!("{}[{}]", atom(get(j, "v").unwrap())?, expr(get(j, "s").unwrap())?),
        "Slice" => {
            let f = |k| match get(j, k) {
                Some(Json::Null) | None => Ok(String::new()),
                Some(x) => expr(x),
            };
            let (lo, hi, st) = (f("lo")?, f("hi")?, f("st")?);
            if st.is_empty() { format!("{lo}:{hi}") } else { format!("{lo}:{hi}:{st}") }
        }
        "IfExp" => format!(
            "({} if {} else {})",
            expr(get(j, "b").unwrap())?,
            expr(get(j, "test").unwrap())?,
            expr(get(j, "o").unwrap())?
        ),
        "FStr" => {
            let mut s = String::from("f\"");
            for p in arr(j, "vals") {
                match tag(p) {
                    "Const" => {
                        if let Some(Json::Str(t)) = get(p, "v") {
                            s += &t.replace('"', "\\\"");
                        }
                    }
                    "FV" => s += &format!("{{{}}}", expr(get(p, "v").unwrap())?),
                    _ => {}
                }
            }
            s + "\""
        }
        k => match super::pyexpr2::expr_ex(k, j)? {
            Some(e) => e,
            None => return Err(format!("expr Python non supportée : {k}")),
        },
    })
}
