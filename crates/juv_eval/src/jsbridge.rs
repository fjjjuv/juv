//! Pont Node.js (M7) — `foreign "node:mod": f(args) -> ty`.
//!
//! Registry of `node:` declarations + routing to `jsworker`
//! (process `node` persistant, protocole lignes-JSON). Le module
//! is loaded by `require("mod")` — `node:` natives and
//! npm installés inclus.

use crate::env::Env;
use crate::error::EvalError;
use crate::pyconv::to_value;
use crate::value::Value;
use std::collections::HashMap;
use std::sync::{Mutex, MutexGuard, OnceLock};

/// `name` → (module, arité, `-> ty` déclaré).
static JS_SYMS: OnceLock<Mutex<HashMap<String, (String, usize, String)>>> =
    OnceLock::new();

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
    // Anti-injection: the module becomes require("mod") in the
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
            juv_rt::terr!("foreign node: invalid name \"{module}\"/\"{name}\"", "foreign node : nom invalide « {module} »/« {name} »"),
            line,
        ));
    }
    let rt = ret.clone().unwrap_or_else(|| "none".to_string());
    if !matches!(
        rt.as_str(),
        "int" | "float" | "bool" | "str" | "none" | "list" | "any"
    ) {
        return Err(EvalError::new(
            juv_rt::terr!(
                "foreign node: unknown return \"{rt}\" (int/float/bool/str/none/list/any)", "foreign node : retour inconnu « {rt} » (int/float/bool/str/none/list/any)"
            ),
            line,
        ));
    }
    syms().insert(name.to_string(), (module.to_string(), params.len(), rt));
    env.set(name, Value::Builtin(Box::leak(name.to_string().into_boxed_str())));
    Ok(())
}

/// T2 — `foreign "wasm:path.wasm": name(params) -> ret`: the file
/// must exist; symbol = wasm export. Transport = Node worker
/// (`WebAssembly.Instance`) — same registry as `node:`.
pub fn register_wasm(
    env: &Env,
    path: &str,
    name: &str,
    params: &[String],
    ret: &Option<String>,
    line: u32,
) -> Result<(), EvalError> {
    if !path.ends_with(".wasm") || !std::path::Path::new(path).is_file() {
        return Err(EvalError::new(
            juv_rt::terr!("foreign wasm: file \"{path}\" not found", "foreign wasm : fichier « {path} » introuvable"),
            line,
        ));
    }
    if name.is_empty() || !name.chars().all(|c| c.is_alphanumeric() || c == '_') {
        return Err(EvalError::new(
            juv_rt::terr!("foreign wasm: invalid export \"{name}\"", "foreign wasm : export invalide « {name} »"),
            line,
        ));
    }
    let rt = ret.clone().unwrap_or_else(|| "none".to_string());
    if !matches!(
        rt.as_str(),
        "int" | "float" | "bool" | "str" | "none" | "any"
    ) {
        return Err(EvalError::new(
            juv_rt::terr!("foreign wasm: unknown return \"{rt}\" (int/float/bool/str/none/any)", "foreign wasm : retour inconnu « {rt} » (int/float/bool/str/none/any)"),
            line,
        ));
    }
    syms().insert(
        name.to_string(),
        (format!("wasm://{path}"), params.len(), rt),
    );
    env.set(name, Value::Builtin(Box::leak(name.to_string().into_boxed_str())));
    Ok(())
}

/// `Some(..)` if `name` is a `foreign node:` declaration —
/// transport = persistent worker (`jsworker`), not a spawn/call.
/// `ctx`/`env`: caller context for Juv imports
/// (`wasm_imp`) — set in TLS for the wasm execution.
pub fn call_js(
    name: &str,
    args: &[Value],
    line: u32,
    ctx: &crate::eval_expr::Ctx,
    env: &crate::env::Env,
) -> Option<Result<Value, EvalError>> {
    let (module, arity, ret) = syms().get(name)?.clone();
    Some((|| {
        if args.len() != arity {
            return Err(EvalError::new(
                juv_rt::terr!("{name}: expected {arity} args, got {}", "{name} : attendu {arity} args, reçu {}", args.len()),
                line,
            ));
        }
        let j = if let Some(w) = module.strip_prefix("wasm://") {
            let _g = crate::wasm::enter(ctx, env);
            crate::jsworker::call_wasm(w, name, args, ret == "str", line)?
        } else {
            crate::jsworker::call(&module, name, args, line)?
        };
        to_value(j, &ret, name, line)
    })())
}
