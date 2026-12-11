//! `foreign "lib": f(a, b) -> ty` — FFI dynamique (B8).
//!
//! The statement loads the library, resolves the symbol and binds the
//! name as `Value::Builtin`; at call time, `call_foreign` marshals
//! each argument by its runtime kind (universal i64 ABI:
//! Int/Bool value, Float bits, Str → `char*`, list<int>/<float> →
//! `[len | data]` buffer — same convention as the codegen).
//! A foreign fn has no Juv body: failure = error, not
//! repli interpréteur.

use crate::env::Env;
use crate::error::EvalError;
use crate::value::Value;
use std::path::Path;
use std::sync::atomic::{AtomicU32, Ordering};

/// Number of external registrations (foreign/cap/bridges) — the
/// VM's `Builtin` fast path skips them all when this is 0.
static EXTN: AtomicU32 = AtomicU32::new(0);
pub(crate) fn ext_mark() { EXTN.fetch_add(1, Ordering::Relaxed); }
pub(crate) fn any_ext() -> bool { EXTN.load(Ordering::Relaxed) != 0 }

/// `foreign "lib": name(params) -> ret` — registers + binds the name.
pub fn run_foreign(
    env: &Env,
    lib: &str,
    name: &str,
    params: &[String],
    ret: &Option<String>,
    line: u32,
) -> Result<(), EvalError> {
    ext_mark();
    // M7 — `python:`/`node:` → subprocess bridge (not LoadLibrary).
    if let Some(module) = lib.strip_prefix("python:") {
        return crate::pybridge::register_py(env, module, name, params, ret, line);
    }
    if let Some(module) = lib.strip_prefix("node:") {
        return crate::jsbridge::register_js(env, module, name, params, ret, line);
    }
    // T3 — runtimes managés : `ruby:Mod`, `php:Classe|""` (fonctions).
    for lang in ["ruby", "php", "java", "dotnet"] {
        if let Some(module) = lib.strip_prefix(&format!("{lang}:")) {
            return crate::langbridge::register_lang(
                env, lang, module, name, params, ret, line,
            );
        }
    }
    // T2 — `wasm:mod.wasm` → WebAssembly exports via the Node worker.
    if let Some(path) = lib.strip_prefix("wasm:") {
        return crate::jsbridge::register_wasm(env, path, name, params, ret, line);
    }
    let rt = juv_cgen::parse_foreign_ret(ret.as_deref()).ok_or_else(|| {
        EvalError::new(
            juv_rt::terr!(
                "foreign: unknown return type {:?} (int/float/bool/str/none/declared struct)", "foreign : type de retour inconnu {:?} (int/float/bool/str/none/struct déclaré)",
                ret.as_deref().unwrap_or("?")
            ),
            line,
        )
    })?;
    let decl = [(name.to_string(), params.len(), rt)];
    match juv_cgen::register_foreign(Path::new(lib), &decl) {
        Err(()) => Err(EvalError::new(
            juv_rt::terr!("foreign: library not found \"{lib}\"", "foreign : bibliothèque introuvable « {lib} »"),
            line,
        )),
        Ok(miss) if !miss.is_empty() => Err(EvalError::new(
            juv_rt::terr!("foreign: symbol \"{}\" missing from \"{lib}\"", "foreign : symbole « {} » absent de « {lib} »", miss[0]),
            line,
        )),
        Ok(_) => {
            // Bound as Builtin → dispatched in call_fn_named.
            env.set(name, Value::Builtin(Box::leak(
                name.to_string().into_boxed_str(),
            )));
            Ok(())
        }
    }
}

/// `foreign "lib": struct Name(f: ty, …)` — declares the layout
/// (no symbol to resolve: the lib isn't opened here).
/// Types de champs : `int`/`float`/`bool`/`str` (slot i64 / bits /
/// 0-1 / `char*`).
pub fn run_foreign_struct(
    _env: &Env,
    _lib: &str,
    name: &str,
    fields: &[(String, String)],
    line: u32,
) -> Result<(), EvalError> {
    let mut fs = Vec::with_capacity(fields.len());
    for (f, t) in fields {
        let ty = match t.as_str() {
            "int" => juv_cgen::Ty::Int,
            "float" => juv_cgen::Ty::Float,
            "bool" => juv_cgen::Ty::Bool,
            "str" => juv_cgen::Ty::CStr,
            other => {
                return Err(EvalError::new(
                    juv_rt::terr!(
                        "struct {name}: unknown field type {other:?} (int/float/bool/str)", "struct {name} : type de champ inconnu {other:?} (int/float/bool/str)"
                    ),
                    line,
                ))
            }
        };
        fs.push((f.clone(), ty));
    }
    juv_cgen::register_struct(name, fs);
    Ok(())
}

