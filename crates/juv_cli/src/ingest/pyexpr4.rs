//! Arm `Call` de `expr` (X1) : builtins os./math./json./sys.

use juv_eval::json_parse::Json;
use super::pyexpr::{arr, expr, get, item, s, tag};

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
    let fj = get(j, "f").unwrap();
    // `.join`/`.format` — méthodes str Python (N45).
    if tag(fj) == "Attr" {
        if let Some(r) = super::pyexpr5::str_method(fj, &ps)? {
            return Ok(r);
        }
        // N66 : `d.keys()/items()/values()` — un dict juv trie ses
        // clés (BTreeMap) où Python garde l'ordre d'insertion :
        // l'itération produit un ordre différent → warning honnête.
        if matches!(s(fj, "a"), "keys" | "items" | "values") {
            eprintln!("{}", juv_rt::terr!(
                "ingest: `.keys()/.items()/.values()` — juv dicts iterate in sorted-key order (Python: insertion order)",
                "ingest : `.keys()/.items()/.values()` — les dicts juv itèrent par clé triée (Python : ordre d'insertion)"));
        }
    }
    let f = expr(fj)?;
    let f = match mapped_call(&f) {
        Some(m) => m,
        None => match f.as_str() {
        // `open(p)` → contenu (str) — `f.read()` devient
        // l'identité (B33) ; mode écriture → refus propre.
        "open" if ps.len() == 1
            || matches!(ps.get(1).map(String::as_str),
                Some("\"r\"") | Some("'r'")) =>
        {
            let p = ps.first().cloned().unwrap_or_default();
            return Ok(format!("read_file({p})"));
        }
        "open" => {
            return Err(juv_rt::terr!("ingest: open(p, mode) unsupported — use write_file/append_file", "ingest : open(p, mode) non supporté — utiliser write_file/append_file"));
        }
        // `f.read()` → `f` (open→read_file rend déjà le
        // contenu) ; `f.close()` → `none` (B33).
        _ if ps.is_empty() && f.ends_with(".read") =>
            return Ok(f[..f.len() - 5].to_string()),
        _ if ps.is_empty() && f.ends_with(".close") =>
            return Ok("none".to_string()),
        _ => {
            // Module Python connu, appel non mappé → refus
            // (jamais de `nom inconnu` au run).
            let root = f.split('.').next().unwrap_or(&f);
            if f.contains('.') && super::pyimp::known_mod(root) {
                return Err(juv_rt::terr!(
                    "ingest: `{f}(...)` unsupported — no juv equivalent (v0)",
                    "ingest : `{f}(...)` non supporté — pas d'équivalent juv (v0)"
                ));
            }
            f.as_str()
        }
        }
    };
    Ok(format!("{f}({})", ps.join(", ")))
}

/// Nom d'appel `os.*`/`math.*`/`json.*`/`sys.*` → builtin juv.
/// `None` = non mappé. Partagé avec `Attr` (pyexpr) : un attribut
/// de module connu qui n'est pas un appel mappé → refus ingest.
pub(super) fn mapped_call(f: &str) -> Option<&'static str> {
    Some(match f {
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
        "os.getcwd" => "cwd",
        "os.getenv" | "os.environ.get" => "env_var",
        "sys.exit" => "exit",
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
        "math.pow" => "pow",
        "json.loads" => "jparse",
        "json.dumps" => "jstr",
        "sys.stdout.write" => "print",
        "sys.stderr.write" => "eprint",
        _ => return None,
    })
}

/// Attribut `mod.name` connu → valeur/builtin juv (`math.pi`…).
/// `None` = non mappé. Partagé avec `from m import name` (stmt2).
pub(super) fn mapped_attr(f: &str) -> Option<&'static str> {
    Some(match f {
        "sys.argv" => "sys_args()",
        "math.pi" => "3.141592653589793",
        "math.e" => "2.718281828459045",
        "math.tau" => "6.283185307179586",
        "math.inf" => "float(\"inf\")",
        "math.nan" => "float(\"nan\")",
        // `os.path` = pur espace-nom (sert dans les appels).
        "os.path" => "os.path",
        _ => return None,
    })
}
