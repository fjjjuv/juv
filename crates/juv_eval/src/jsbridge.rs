//! Pont Node.js (M7) — `foreign "node:mod": f(args) -> ty`.
//!
//! Registre des déclarations `node:` + routage vers `jsworker`
//! (process `node` persistant, protocole lignes-JSON). Le module
//! est chargé par `require("mod")` — natifs `node:` et paquets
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

/// `Some(..)` si `name` est une déclaration `foreign node:` —
/// transport = worker persistant (`jsworker`), pas un spawn/appel.
pub fn call_js(name: &str, args: &[Value], line: u32) -> Option<Result<Value, EvalError>> {
    let (module, arity, ret) = syms().get(name)?.clone();
    Some((|| {
        if args.len() != arity {
            return Err(EvalError::new(
                format!("{name} : attendu {arity} args, reçu {}", args.len()),
                line,
            ));
        }
        let j = crate::jsworker::call(&module, name, args, line)?;
        to_value(j, &ret, name, line)
    })())
}
