//! Pont Node.js (M7) — `foreign "node:mod": f(args) -> ty`.
//!
//! Même protocole que `pybridge` : subprocess `node -e …`, args
//! JSON sur stdin, `JSON.stringify` du résultat sur stdout. Le
//! module est chargé par `require("mod")` — `node:crypto` →
//! `require("crypto")`, un paquet npm installé marche pareil.
//!
//! `node` cherché une fois ; spawn par appel (~40 ms) — v0 honnête.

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
static JS_SYMS: OnceLock<Mutex<HashMap<String, (String, usize, String)>>> =
    OnceLock::new();
static JS_EXE: OnceLock<String> = OnceLock::new();

fn syms() -> MutexGuard<'static, HashMap<String, (String, usize, String)>> {
    JS_SYMS
        .get_or_init(|| Mutex::new(HashMap::new()))
        .lock()
        .unwrap()
}

/// `foreign "node:mod": name(params) -> ret` — enregistre + lie.
pub fn register_js(
    env: &Env,
    module: &str,
    name: &str,
    params: &[String],
    ret: &Option<String>,
    line: u32,
) -> Result<(), EvalError> {
    // Anti-injection : le module devient require("mod") dans le
    // script `-e` — identifiants/segments de chemins seulement
    // (`node:crypto` et `lodash/fp` OK).
    let ok = |s: &str| {
        !s.is_empty()
            && s.chars()
                .all(|c| c.is_alphanumeric() || matches!(c, '_' | '.' | '-' | '/' | ':' | '@'))
            && !s.starts_with('.')
            && !s.contains("..")
    };
    if !ok(module) || !ok(name) {
        return Err(EvalError::new(
            format!("foreign node : nom invalide « {module} »/« {name} »"),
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
                "foreign node : retour inconnu « {rt} » (int/float/bool/str/none/list/any)"
            ),
            line,
        ));
    }
    syms().insert(name.to_string(), (module.to_string(), params.len(), rt));
    env.set(name, Value::Builtin(Box::leak(name.to_string().into_boxed_str())));
    Ok(())
}

/// `Some(..)` si `name` est une déclaration `foreign node:`.
pub fn call_js(name: &str, args: &[Value], line: u32) -> Option<Result<Value, EvalError>> {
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
        let out = run_js(&module, name, &payload, line)?;
        let j = from_json(&out).map_err(|m| {
            EvalError::new(format!("{name} : sortie Node invalide ({m})"), line)
        })?;
        to_value(j, &ret, name, line)
    })())
}

/// `node -e <script> mod func` — stdin JSON → stdout JSON.
/// `mod` = ce qui suit `foreign "node:…"` → `require("mod")`.
fn run_js(module: &str, func: &str, payload: &str, line: u32) -> Result<String, EvalError> {
    let exe = js_exe().ok_or_else(|| {
        EvalError::new("foreign node : runtime `node` introuvable", line)
    })?;
    let req = module;
    let script = "const fs=require('fs'),a=JSON.parse(fs.readFileSync(0,'utf8'));\
        const m=require(process.argv[1]);\
        console.log(JSON.stringify(m[process.argv[2]](...a)))";
    let mut child = Command::new(exe)
        .args(["-e", script, req, func])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| EvalError::new(format!("foreign node : spawn ({e})"), line))?;
    child
        .stdin
        .take()
        .unwrap()
        .write_all(payload.as_bytes())
        .map_err(|e| EvalError::new(format!("foreign node : stdin ({e})"), line))?;
    let out = child
        .wait_with_output()
        .map_err(|e| EvalError::new(format!("foreign node : wait ({e})"), line))?;
    if !out.status.success() {
        let e = String::from_utf8_lossy(&out.stderr);
        let last = e.lines().find(|l| l.contains("Error") || l.contains("error"))
            .unwrap_or(e.trim())
            .trim();
        return Err(EvalError::new(
            format!("foreign node {module}.{func} : {last}"),
            line,
        ));
    }
    String::from_utf8(out.stdout)
        .map(|s| s.trim().to_string())
        .map_err(|_| EvalError::new("foreign node : sortie non-UTF8", line))
}

/// `node` une fois — `""` mémorisé = non trouvé (pas de retry).
fn js_exe() -> Option<String> {
    match JS_EXE.get_or_init(|| {
        if Command::new("node").arg("--version").output().is_ok() {
            "node".to_string()
        } else {
            String::new()
        }
    }) {
        s if s.is_empty() => None,
        s => Some(s.clone()),
    }
}
