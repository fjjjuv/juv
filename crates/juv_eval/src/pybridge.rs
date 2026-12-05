//! Pont Python (M7) — `foreign "python:module": f(args) -> ty`.
//!
//! Un `foreign` dont la lib commence par `python:` n'appelle pas
//! LoadLibrary : le symbole est routé vers un **subprocess**
//! `python -c …` qui reçoit les args en JSON sur stdin et rend le
//! résultat en JSON sur stdout. Lent par appel (~30 ms, spawn) —
//! la version honnête v0 ; le worker persistant est la suite X2.
//!
//! `python`/`python3` cherchés dans l'ordre, résolution cachée.

use crate::env::Env;
use crate::error::EvalError;
use crate::json::to_json;
use crate::json_parse::from_json;
use crate::pyconv::to_value;
use crate::value::Value;
use std::collections::HashMap;
use std::io::Write;
use std::process::{Command, Stdio};
use std::sync::{Mutex, MutexGuard, OnceLock};

/// `name` → (module, arité, `-> ty` déclaré).
static PY_SYMS: OnceLock<Mutex<HashMap<String, (String, usize, String)>>> =
    OnceLock::new();
/// Binaire Python résolu une fois (`python` puis `python3`).
static PY_EXE: OnceLock<String> = OnceLock::new();

fn syms() -> MutexGuard<'static, HashMap<String, (String, usize, String)>> {
    PY_SYMS
        .get_or_init(|| Mutex::new(HashMap::new()))
        .lock()
        .unwrap()
}

/// `foreign "python:mod": name(params) -> ret` — enregistre + lie.
pub fn register_py(
    env: &Env,
    module: &str,
    name: &str,
    params: &[String],
    ret: &Option<String>,
    line: u32,
) -> Result<(), EvalError> {
    // Noms restreints aux identifiants Python — anti-injection dans
    // le script `-c` (le module devient `__import__("mod")`).
    let ok = |s: &str| {
        !s.is_empty()
            && s.chars().all(|c| c.is_alphanumeric() || c == '_' || c == '.')
            && !s.starts_with('.')
            && !s.ends_with('.')
            && !s.contains("..")
    };
    if !ok(module) || !ok(name) {
        return Err(EvalError::new(
            format!("foreign python : nom invalide « {module} »/« {name} »"),
            line,
        ));
    }
    let rt = ret.clone().unwrap_or_else(|| "none".to_string());
    if !matches!(
        rt.as_str(),
        "int" | "float" | "bool" | "str" | "none" | "list" | "any"
    ) {
        return Err(EvalError::new(
            format!(
                "foreign python : retour inconnu « {rt} » (int/float/bool/str/none/list/any)"
            ),
            line,
        ));
    }
    syms().insert(name.to_string(), (module.to_string(), params.len(), rt));
    env.set(name, Value::Builtin(Box::leak(name.to_string().into_boxed_str())));
    Ok(())
}

/// `Some(..)` si `name` est une déclaration `foreign python:` —
/// le Some intérieur porte Ok(valeur) ou Err(erreur propre).
pub fn call_py(name: &str, args: &[Value], line: u32) -> Option<Result<Value, EvalError>> {
    let (module, arity, ret) = syms().get(name)?.clone();
    Some((|| {
        if args.len() != arity {
            return Err(EvalError::new(
                format!("{name} : attendu {arity} args, reçu {}", args.len()),
                line,
            ));
        }
        let payload = to_json(&Value::list(args.to_vec()))
            .map_err(|m| EvalError::new(format!("{name} : {m}"), line))?;
        let out = run_py(&module, name, &payload, line)?;
        let j = from_json(&out).map_err(|m| {
            EvalError::new(format!("{name} : sortie Python invalide ({m})"), line)
        })?;
        to_value(j, &ret, name, line)
    })())
}

/// `python -c <script> mod func` — args JSON sur stdin (pas de
/// limite argv), résultat JSON sur stdout, erreurs sur stderr.
fn run_py(module: &str, func: &str, payload: &str, line: u32) -> Result<String, EvalError> {
    let exe = py_exe().ok_or_else(|| {
        EvalError::new(
            "foreign python : interpréteur `python`/`python3` introuvable",
            line,
        )
    })?;
    let script = "import sys,json;m=__import__(sys.argv[1]);\
        print(json.dumps(getattr(m,sys.argv[2])(*json.loads(sys.stdin.read()))))";
    let mut child = Command::new(exe)
        .args(["-c", script, module, func])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| EvalError::new(format!("foreign python : spawn ({e})"), line))?;
    child
        .stdin
        .take()
        .unwrap()
        .write_all(payload.as_bytes())
        .map_err(|e| EvalError::new(format!("foreign python : stdin ({e})"), line))?;
    let out = child
        .wait_with_output()
        .map_err(|e| EvalError::new(format!("foreign python : wait ({e})"), line))?;
    if !out.status.success() {
        let e = String::from_utf8_lossy(&out.stderr);
        // Traceback complet en stderr — on garde la dernière ligne
        // non vide (`XyzError: message`), plus lisible.
        let last = e
            .lines()
            .filter(|l| !l.trim().is_empty())
            .last()
            .unwrap_or("")
            .trim();
        return Err(EvalError::new(
            format!("foreign python {module}.{func} : {last}"),
            line,
        ));
    }
    String::from_utf8(out.stdout)
        .map(|s| s.trim().to_string())
        .map_err(|_| EvalError::new("foreign python : sortie non-UTF8", line))
}

/// `python` puis `python3` — `""` mémorisé = non trouvé (pas de retry).
fn py_exe() -> Option<String> {
    match PY_EXE.get_or_init(|| {
        ["python", "python3"]
            .iter()
            .find(|e| Command::new(*e).arg("--version").output().is_ok())
            .map(|e| e.to_string())
            .unwrap_or_default()
    }) {
        s if s.is_empty() => None,
        s => Some(s.clone()),
    }
}
