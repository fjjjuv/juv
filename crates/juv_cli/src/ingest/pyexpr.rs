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
fn item(j: &Json) -> &str {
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
            let f = expr(get(j, "f").unwrap())?;
            let f = match f.as_str() {
                "os.walk" => "walk",
                "os.listdir" => "ls",
                "os.mkdir" | "os.makedirs" => "mkdir",
                "os.remove" | "os.unlink" | "os.rmdir" => "rm",
                "os.rename" => "mv",
                "os.path.join" => "join_path",
                "os.path.basename" => "basename",
                "os.path.dirname" => "dirname",
                "os.path.isdir" => "is_dir",
                "os.path.exists" => "exists",
                "os.system" => "sh",
                "math.sqrt" => "sqrt",
                "math.fabs" => "abs",
                "math.floor" => "floor",
                "math.ceil" | "math.ceiling" => "ceil",
                "math.sin" => "sin",
                "math.cos" => "cos",
                "math.tan" => "tan",
                "math.asin" => "asin",
                "math.acos" => "acos",
                "math.atan" => "atan",
                "math.atan2" => "atan2",
                "math.exp" => "exp",
                "math.expm1" => "expm1",
                "math.log" => "log",
                "math.log2" => "log2",
                "math.log10" => "log10",
                "math.log1p" => "log1p",
                "math.hypot" => "hypot",
                "math.cbrt" => "cbrt",
                "json.loads" => "jparse",
                "json.dumps" => "jstr",
                "sys.stdout.write" => "print",
                "sys.stderr.write" => "eprint",
                // `open(p)` → contenu (str) — `f.read()` devient
                // l'identité (B33) ; mode écriture → warning.
                "open" if ps.len() == 1
                    || matches!(ps.get(1).map(String::as_str),
                        Some("\"r\"") | Some("'r'")) =>
                {
                    let p = ps.first().cloned().unwrap_or_default();
                    return Ok(format!("read_file({p})"));
                }
                "open" => {
                    eprintln!("{}", juv_rt::terr!("ingest: open(p, mode) — use write_file/append_file", "ingest : open(p, mode) — utiliser write_file/append_file"));
                    f.as_str()
                }
                // `f.read()` → `f` (open→read_file rend déjà le
                // contenu) ; `f.close()` → `none` (B33).
                _ if ps.is_empty() && f.ends_with(".read") =>
                    return Ok(f[..f.len() - 5].to_string()),
                _ if ps.is_empty() && f.ends_with(".close") =>
                    return Ok("none".to_string()),
                _ => {
                    if f.starts_with("os.")
                        || f.starts_with("math.")
                        || f.starts_with("json.")
                        || f.starts_with("sys.")
                    {
                        eprintln!("{}", juv_rt::terr!("ingest: unmapped module call: {f}", "ingest : appel de module non mappé : {f}"));
                    }
                    f.as_str()
                }
            };
            format!("{f}({})", ps.join(", "))
        }
        "Attr" => {
            let v = atom(get(j, "v").unwrap())?;
            let a = s(j, "a");
            match format!("{v}.{a}").as_str() {
                "sys.argv" => "sys_args()".to_string(),
                "math.pi" => "3.141592653589793".to_string(),
                "math.e" => "2.718281828459045".to_string(),
                "math.tau" => "6.283185307179586".to_string(),
                _ => format!("{v}.{a}"),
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
