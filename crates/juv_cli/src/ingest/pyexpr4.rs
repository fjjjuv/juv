//! Arm `Call` de `expr` (X1) : builtins os./math./json./sys.

use juv_eval::json_parse::Json;
use super::pyexpr::{arr, expr, get, item};

pub(super) fn call(j: &Json) -> Result<String, String> {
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
    Ok(format!("{f}({})", ps.join(", ")))
}
