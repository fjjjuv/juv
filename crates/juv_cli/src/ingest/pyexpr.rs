//! Juv expression emission for `juv ingest` (X1): JSON tree
//! tagué (`pyast.rs`) → texte d'expression Juv parentésé.
//! JSON access helpers: `tag/get/arr/s`.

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
pub(super) fn item(j: &Json) -> &str {
    if let Json::Str(s) = j { s } else { "" }
}

use super::pyexpr2::{atom, binop, cmp};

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
        // `(x := v)` — runtime `__walrus`: binds in the current
        // scope, returns v (lazy: only if evaluated).
        "Walrus" => format!(
            "__walrus(\"{}\", {})",
            s(j, "n"),
            expr(get(j, "v").unwrap())?
        ),
        "BinOp" => {
            let (l, r) = (
                expr(get(j, "l").unwrap())?,
                expr(get(j, "r").unwrap())?,
            );
            // Juv has no `<<`/`>>`/`&`/`|`/`^` → bitwise builtins.
            match s(j, "op") {
                "LShift" => format!("shl({l}, {r})"),
                "RShift" => format!("shr({l}, {r})"),
                "BitOr" => format!("bor({l}, {r})"),
                "BitAnd" => format!("band({l}, {r})"),
                "BitXor" => format!("bxor({l}, {r})"),
                op => format!("({l} {} {r})", binop(op)?),
            }
        }
        "BoolOp" => super::pyexpr3::boolop(j)?,
        "UnOp" => match s(j, "op") {
            "USub" => format!("(-{})", expr(get(j, "v").unwrap())?),
            "UAdd" => expr(get(j, "v").unwrap())?,
            "Not" => format!("(not {})", expr(get(j, "v").unwrap())?),
            "Invert" => format!("bnot({})", expr(get(j, "v").unwrap())?),
            k => return Err(juv_rt::terr!("unsupported unary op: {k}", "op unaire non supporté : {k}")),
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
        "Call" => super::pyexpr4::call(j)?,
        "Attr" => {
            let v = atom(get(j, "v").unwrap())?;
            let a = super::pydunder::name(s(j, "a")).unwrap_or_else(|| s(j, "a"));
            let full = format!("{v}.{a}");
            match full.as_str() {
                "sys.argv" => "sys_args()".to_string(),
                "math.pi" => "3.141592653589793".to_string(),
                "math.e" => "2.718281828459045".to_string(),
                "math.tau" => "6.283185307179586".to_string(),
                "math.inf" => "float(\"inf\")".to_string(),
                "math.nan" => "float(\"nan\")".to_string(),
                // `os.path` = pur espace-nom (sert dans les appels).
                "os.path" => full,
                _ => {
                    // Attribut de module connu qui n'est pas un
                    // appel mappé → refus (jamais `nom inconnu`).
                    if super::pyimp::known_mod(&v)
                        && super::pyexpr4::mapped_call(&full).is_none()
                    {
                        return Err(juv_rt::terr!(
                            "ingest: `{full}` unsupported — no juv equivalent (v0)",
                            "ingest : `{full}` non supporté — pas d'équivalent juv (v0)"
                        ));
                    }
                    full
                }
            }
        }
        "List" => {
            let ps: Result<Vec<String>, String> = arr(j, "elts").iter().map(expr).collect();
            format!("[{}]", ps?.join(", "))
        }
        "Dict" => super::pyexpr3::dict(j)?,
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
        "FStr" => super::pyexpr3::fstr(j)?,
        // `k = v` (arg nommé, R `f(a, k=v)`) — pas de kwargs juv (B31).
        "Pair" => return Err(juv_rt::terr!(
            "named argument (k = v) not supported (v0)",
            "argument nommé (k = v) non supporté (v0)")),
        k => match super::pyexpr2::expr_ex(k, j)? {
            Some(e) => e,
            None => {
                return Err(juv_rt::terr!("unsupported Python expr: {k}", "expr Python non supportée : {k}"))
            }
        },
    })
}
