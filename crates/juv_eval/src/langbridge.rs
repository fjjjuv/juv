//! Ponts runtimes managés (T3) — `foreign "ruby:mod": f(a) -> ty`,
//! `foreign "php:mod": f(a) -> ty`. Same registry/protocol as
//! `pybridge`/`jsbridge` ; transport = `langworker` (process
//! persistant lignes-JSON). `ruby:Math` = classe/module ; `php:` seul
//! = global function (`call_user_func`).

use crate::env::Env;
use crate::error::EvalError;
use crate::pyconv::to_value;
use crate::value::Value;
use std::collections::HashMap;
use std::sync::{Mutex, MutexGuard, OnceLock};

/// `name` → (lang, module, arité, `-> ty` déclaré).
static SYMS: OnceLock<Mutex<HashMap<String, (String, String, usize, String)>>> =
    OnceLock::new();

fn syms() -> MutexGuard<'static, HashMap<String, (String, String, usize, String)>> {
    SYMS.get_or_init(|| Mutex::new(HashMap::new()))
        .lock()
        .unwrap()
}

/// `foreign "lang:mod": name(params) -> ret` — `lang` = ruby/php.
pub fn register_lang(
    env: &Env,
    lang: &str,
    module: &str,
    name: &str,
    params: &[String],
    ret: &Option<String>,
    line: u32,
) -> Result<(), EvalError> {
    let ok = |s: &str| {
        s.chars()
            .all(|c| c.is_alphanumeric() || matches!(c, '_' | '.' | ':' | '\\'))
            && !s.starts_with('.')
            && !s.contains("..")
    };
    if !ok(name) || (!module.is_empty() && !ok(module)) {
        return Err(EvalError::new(
            juv_rt::terr!("foreign {lang}: invalid name \"{module}\"/\"{name}\"", "foreign {lang} : nom invalide « {module} »/« {name} »"),
            line,
        ));
    }
    let rt = ret.clone().unwrap_or_else(|| "none".to_string());
    if !matches!(
        rt.as_str(),
        "int" | "float" | "bool" | "str" | "none" | "list" | "any"
    ) {
        return Err(EvalError::new(
            juv_rt::terr!("foreign {lang}: unknown return \"{rt}\"", "foreign {lang} : retour inconnu « {rt} »"),
            line,
        ));
    }
    syms().insert(
        name.to_string(),
        (lang.to_string(), module.to_string(), params.len(), rt),
    );
    env.set(name, Value::Builtin(Box::leak(name.to_string().into_boxed_str())));
    Ok(())
}

/// `Some(..)` if `name` is a `foreign ruby:/php:` declaration.
pub fn call_lang(
    name: &str,
    args: &[Value],
    named: &[(String, Value)],
    line: u32,
) -> Option<Result<Value, EvalError>> {
    let (lang, module, arity, ret) = syms().get(name)?.clone();
    Some((|| {
        if args.len() != arity {
            return Err(EvalError::new(
                juv_rt::terr!("{name}: expected {arity} args, got {}", "{name} : attendu {arity} args, reçu {}", args.len()),
                line,
            ));
        }
        let j = crate::langworker::call(&lang, &module, name, args, named, line)?;
        to_value(j, &ret, name, line)
    })())
}

