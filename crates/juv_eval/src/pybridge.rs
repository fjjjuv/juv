//! Python bridge (M7) — `foreign "python:module": f(args) -> ty`.
//!
//! Registry of `python:` declarations + routing to `pyworker`
//! (process `python -u` persistant, protocole lignes-JSON).
//! Python state survives between Juv calls (shared session).

use crate::env::Env;
use crate::error::EvalError;
use crate::pyconv::to_value;
use crate::value::Value;
use std::collections::HashMap;
use std::sync::{Mutex, MutexGuard, OnceLock};

/// `name` → (module, arité, `-> ty` déclaré).
static PY_SYMS: OnceLock<Mutex<HashMap<String, (String, usize, String)>>> =
    OnceLock::new();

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
    // Names restricted to Python identifiers — anti-injection into
    // the `-c` script (the module becomes `__import__("mod")`).
    let ok = |s: &str| {
        !s.is_empty()
            && s.chars().all(|c| c.is_alphanumeric() || c == '_' || c == '.')
            && !s.starts_with('.')
            && !s.ends_with('.')
            && !s.contains("..")
    };
    if !ok(module) || !ok(name) {
        return Err(EvalError::new(
            juv_rt::terr!("foreign python: invalid name \"{module}\"/\"{name}\"", "foreign python : nom invalide « {module} »/« {name} »"),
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
                "foreign python: unknown return \"{rt}\" (int/float/bool/str/none/list/any)", "foreign python : retour inconnu « {rt} » (int/float/bool/str/none/list/any)"
            ),
            line,
        ));
    }
    syms().insert(name.to_string(), (module.to_string(), params.len(), rt));
    env.set(name, Value::Builtin(Box::leak(name.to_string().into_boxed_str())));
    Ok(())
}

/// `Some(..)` if `name` is a `foreign python:` declaration —
/// the inner Some carries Ok(value) or Err(clean error).
/// Transport = persistent worker (`pyworker`), not a spawn/call.
pub fn call_py(name: &str, args: &[Value], line: u32) -> Option<Result<Value, EvalError>> {
    let (module, arity, ret) = syms().get(name)?.clone();
    Some((|| {
        if args.len() != arity {
            return Err(EvalError::new(
                juv_rt::terr!("{name}: expected {arity} args, got {}", "{name} : attendu {arity} args, reçu {}", args.len()),
                line,
            ));
        }
        let j = crate::pyworker::call(&module, name, args, line)?;
        to_value(j, &ret, name, line)
    })())
}
