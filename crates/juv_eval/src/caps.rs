//! I-4 PPS v0 — Protocole de Pont Sémantique : appels par capacité.
//! `tri = capable("tri", 1, ["python:heapq.nlargest", "node:lodash.sortBy",
//! "c:sort.dll:sort_i64:int"])` résout la **première implémentation
//! disponible** et lie `tri` dessus — le code appelant ne nomme
//! jamais le langage cible. Specs : `python:mod.f` · `node:mod.f` ·
//! `wasm:f.wasm:f` · `ruby:Mod.f` · `php:f` · `c:lib:sym[:ret]`.

use crate::env::Env;
use crate::error::EvalError;
use crate::value::Value;
use std::collections::HashMap;
use std::sync::{Mutex, MutexGuard, OnceLock};

/// `cap` → nom de l'implémentation liée (builtin réel).
static CAPS: OnceLock<Mutex<HashMap<String, String>>> = OnceLock::new();

fn caps() -> MutexGuard<'static, HashMap<String, String>> {
    CAPS.get_or_init(|| Mutex::new(HashMap::new()))
        .lock()
        .unwrap()
}

/// `capable(cap, arité, specs)` → `Builtin(cap)` liée à la 1ʳᵉ
/// impl dispo. `None` propagé si aucune spec n'enregistre.
pub fn capable(
    env: &Env,
    cap: &str,
    arity: usize,
    specs: &[Value],
    line: u32,
) -> Result<Value, EvalError> {
    let params: Vec<String> =
        (0..arity).map(|i| format!("p{i}")).collect();
    for s in specs {
        let Value::Str(spec) = s else {
            return Err(EvalError::new("capable : specs = strings", line));
        };
        if let Some(imp) = try_spec(env, spec, &params, line)? {
            caps().insert(cap.to_string(), imp);
            let leaked: &'static str =
                Box::leak(cap.to_string().into_boxed_str());
            env.set(cap, Value::Builtin(leaked));
            return Ok(Value::Builtin(leaked));
        }
    }
    Err(EvalError::new(
        format!("capable '{cap}' : aucune implémentation disponible"),
        line,
    ))
}

/// `Some(..)` si `name` est une capacité liée → route vers l'impl.
pub fn call_cap(
    name: &str,
    args: &[Value],
    line: u32,
) -> Option<Result<Value, EvalError>> {
    let imp = caps().get(name)?.clone();
    crate::foreign::call_foreign(&imp, args, line)
}

/// Tente une spec → `Some(nom_impl)` si enregistrée et liée.
fn try_spec(
    env: &Env,
    spec: &str,
    params: &[String],
    line: u32,
) -> Result<Option<String>, EvalError> {
    let any = Some("any".to_string());
    let bind = |env: &Env, imp: &str| {
        let l: &'static str = Box::leak(imp.to_string().into_boxed_str());
        env.set(imp, Value::Builtin(l));
        Some(imp.to_string())
    };
    // `python:mod.f` / `node:mod.f` / `ruby:Mod.f` : dernier segment
    // = symbole ; `php:f` : fonction globale (module "").
    for lang in ["python", "node", "ruby"] {
        if let Some(mf) = spec.strip_prefix(&format!("{lang}:")) {
            let Some((m, f)) = mf.rsplit_once('.') else {
                return Err(EvalError::new(
                    format!("capable : spec {lang} = « {lang}:mod.f »"),
                    line,
                ));
            };
            let r = match lang {
                "python" => crate::pybridge::register_py(
                    env, m, f, params, &any, line,
                ),
                "node" => crate::jsbridge::register_js(
                    env, m, f, params, &any, line,
                ),
                _ => crate::langbridge::register_lang(
                    env, lang, m, f, params, &any, line,
                ),
            };
            return match r {
                Ok(()) => Ok(bind(env, f)),
                Err(_) => Ok(None), // indisponible → spec suivante
            };
        }
    }
    if let Some(f) = spec.strip_prefix("php:") {
        return match crate::langbridge::register_lang(
            env, "php", "", f, params, &any, line,
        ) {
            Ok(()) => Ok(bind(env, f)),
            Err(_) => Ok(None),
        };
    }
    if let Some(rest) = spec.strip_prefix("wasm:") {
        let Some((path, f)) = rest.rsplit_once(':') else {
            return Err(EvalError::new("capable : spec wasm = « wasm:f.wasm:f »", line));
        };
        return match crate::jsbridge::register_wasm(
            env, path, f, params, &any, line,
        ) {
            Ok(()) => Ok(bind(env, f)),
            Err(_) => Ok(None),
        };
    }
    if let Some(rest) = spec.strip_prefix("c:") {
        // `c:lib.dll:sym[:ret]` — ret optionnel (défaut `int`).
        let mut it = rest.rsplitn(2, ':');
        let (last, before) = (it.next().unwrap_or(""), it.next().unwrap_or(""));
        let rt = juv_cgen::parse_foreign_ret(Some(last)).map(|_| last);
        let (lib, sym, ret) = match rt {
            Some(_) if before.contains(':') => {
                let (l, s) = before.rsplit_once(':').unwrap();
                (l, s, last)
            }
            _ => (before, last, "int"),
        };
        let rt = juv_cgen::parse_foreign_ret(Some(ret))
            .unwrap_or(juv_cgen::Ty::Int);
        let decl = [(sym.to_string(), params.len(), rt)];
        return match juv_cgen::register_foreign(
            std::path::Path::new(lib),
            &decl,
        ) {
            Ok(miss) if miss.is_empty() => Ok(bind(env, sym)),
            _ => Ok(None),
        };
    }
    Ok(None)
}
