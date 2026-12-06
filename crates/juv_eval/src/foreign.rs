//! `foreign "lib": f(a, b) -> ty` — FFI dynamique (B8).
//!
//! Le statement charge la bibliothèque, résout le symbole et lie le
//! nom en `Value::Builtin` ; à l'appel, `call_foreign` marshale
//! chaque argument selon son kind runtime (ABI i64 universelle :
//! Int/Bool valeur, Float bits, Str → `char*`, list<int>/<float> →
//! buffer `[len | data]` — même convention que le codegen).
//! Une fn foreign n'a pas de corps Juv : échec = erreur, pas de
//! repli interpréteur.

use crate::env::Env;
use crate::error::EvalError;
use crate::value::Value;
use std::path::Path;
use std::sync::atomic::{AtomicU32, Ordering};

/// Nombre d'enregistrements externes (foreign/cap/bridges) — le
/// fast path `Builtin` de la VM les saute tous quand c'est 0.
static EXTN: AtomicU32 = AtomicU32::new(0);
pub(crate) fn ext_mark() { EXTN.fetch_add(1, Ordering::Relaxed); }
pub(crate) fn any_ext() -> bool { EXTN.load(Ordering::Relaxed) != 0 }

/// `foreign "lib": name(params) -> ret` — enregistre + lie le nom.
pub fn run_foreign(
    env: &Env,
    lib: &str,
    name: &str,
    params: &[String],
    ret: &Option<String>,
    line: u32,
) -> Result<(), EvalError> {
    ext_mark();
    // M7 — `python:`/`node:` → pont subprocess (pas LoadLibrary).
    if let Some(module) = lib.strip_prefix("python:") {
        return crate::pybridge::register_py(env, module, name, params, ret, line);
    }
    if let Some(module) = lib.strip_prefix("node:") {
        return crate::jsbridge::register_js(env, module, name, params, ret, line);
    }
    // T3 — runtimes managés : `ruby:Mod`, `php:Classe|""` (fonctions).
    for lang in ["ruby", "php"] {
        if let Some(module) = lib.strip_prefix(&format!("{lang}:")) {
            return crate::langbridge::register_lang(
                env, lang, module, name, params, ret, line,
            );
        }
    }
    // T2 — `wasm:mod.wasm` → exports WebAssembly via le worker Node.
    if let Some(path) = lib.strip_prefix("wasm:") {
        return crate::jsbridge::register_wasm(env, path, name, params, ret, line);
    }
    let rt = juv_cgen::parse_foreign_ret(ret.as_deref()).ok_or_else(|| {
        EvalError::new(
            format!(
                "foreign : type de retour inconnu {:?} (int/float/bool/str/none/struct déclaré)",
                ret.as_deref().unwrap_or("?")
            ),
            line,
        )
    })?;
    // `-> Point` : la fn retourne un pointeur de champs — mémorise
    // le layout pour décoder le Dict à l'appel.
    if rt == juv_cgen::Ty::Struct {
        if let Some(st) = ret.as_deref() {
            juv_cgen::register_ret_struct(name, st);
        }
    }
    let decl = [(name.to_string(), params.len(), rt)];
    match juv_cgen::register_foreign(Path::new(lib), &decl) {
        Err(()) => Err(EvalError::new(
            format!("foreign : bibliothèque introuvable « {lib} »"),
            line,
        )),
        Ok(miss) if !miss.is_empty() => Err(EvalError::new(
            format!("foreign : symbole « {} » absent de « {lib} »", miss[0]),
            line,
        )),
        Ok(_) => {
            // Lié comme Builtin → dispatché dans call_fn_named.
            env.set(name, Value::Builtin(Box::leak(
                name.to_string().into_boxed_str(),
            )));
            Ok(())
        }
    }
}

/// `foreign "lib": struct Name(f: ty, …)` — déclare le layout
/// (aucun symbole à résoudre : la lib n'est pas ouverte ici).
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
                    format!(
                        "struct {name} : type de champ inconnu {other:?} (int/float/bool/str)"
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

