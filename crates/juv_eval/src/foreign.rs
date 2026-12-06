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
use juv_cgen::Ty;
use std::ffi::{CStr, CString};
use std::path::Path;

/// `foreign "lib": name(params) -> ret` — enregistre + lie le nom.
pub fn run_foreign(
    env: &Env,
    lib: &str,
    name: &str,
    params: &[String],
    ret: &Option<String>,
    line: u32,
) -> Result<(), EvalError> {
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
                "foreign : type de retour inconnu {:?} (int/float/bool/str/none)",
                ret.as_deref().unwrap_or("?")
            ),
            line,
        )
    })?;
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

/// Appel d'une fn `foreign` : marshalling par kind runtime → i64.
/// `None` = `name` n'est pas une déclaration foreign.
pub fn call_foreign(
    name: &str,
    args: &[Value],
    line: u32,
) -> Option<Result<Value, EvalError>> {
    // I-4 PPS : capacité liée → routé vers l'impl résolue.
    if let Some(r) = crate::caps::call_cap(name, args, line) {
        return Some(r);
    }
    let Some((arity, ret)) = juv_cgen::foreign_sig(name) else {
        // M7 — pas dans le registre C : `python:` ou `node:`.
        if let Some(r) = crate::pybridge::call_py(name, args, line) {
            return Some(r);
        }
        if let Some(r) = crate::jsbridge::call_js(name, args, line) {
            return Some(r);
        }
        return crate::langbridge::call_lang(name, args, &[], line);
    };
    if args.len() != arity {
        return Some(Err(EvalError::new(
            format!("{name} : attendu {arity} args, reçu {}", args.len()),
            line,
        )));
    }
    // Buffers et CString gardés vivants pendant l'appel.
    let mut bufs: Vec<Vec<i64>> = Vec::new();
    let mut cstrs: Vec<CString> = Vec::new();
    let mut bits = Vec::with_capacity(args.len());
    for a in args {
        match a {
            Value::Int(i) => bits.push(*i),
            Value::Bool(b) => bits.push(*b as i64),
            Value::Float(f) => bits.push(f.to_bits() as i64),
            Value::None => bits.push(0),
            Value::Str(s) => match CString::new(s.as_str()) {
                Ok(c) => {
                    cstrs.push(c);
                    bits.push(cstrs.last().unwrap().as_ptr() as i64);
                }
                Err(_) => {
                    return Some(Err(EvalError::new(
                        format!("{name} : string avec NUL interne"),
                        line,
                    )))
                }
            },
            Value::List(l) => {
                let it = l.lock().unwrap();
                let (all_i, all_f) = (
                    it.iter().all(|x| matches!(x, Value::Int(_))),
                    it.iter().all(|x| matches!(x, Value::Float(_))),
                );
                if !it.is_empty() && !all_i && !all_f {
                    return Some(Err(EvalError::new(
                        format!("{name} : liste non homogène (int/float requis)"),
                        line,
                    )));
                }
                let mut b = Vec::with_capacity(it.len() + 1);
                b.push(it.len() as i64);
                b.extend(it.iter().map(|x| match x {
                    Value::Int(i) => *i,
                    Value::Float(f) => f.to_bits() as i64,
                    _ => 0,
                }));
                bufs.push(b);
                bits.push(bufs.last().unwrap().as_ptr() as i64);
            }
            other => {
                return Some(Err(EvalError::new(
                    format!("{} : type {} non passable en FFI", name, other.type_name()),
                    line,
                )))
            }
        }
    }
    let r = juv_cgen::native_call(name, &bits).unwrap_or(0);
    Some(Ok(match ret {
        Ty::Int | Ty::Void => {
            if ret == Ty::Void { Value::None } else { Value::Int(r) }
        }
        Ty::Bool => Value::Bool(r != 0),
        Ty::Float => Value::Float(f64::from_bits(r as u64)),
        // `-> str` : copie du char* C — la mémoire appartient au
        // callee (doit rester valide ; pas de free ici).
        Ty::CStr => unsafe {
            let p = r as *const i8;
            if p.is_null() {
                Value::None
            } else {
                Value::Str(CStr::from_ptr(p).to_string_lossy().into_owned())
            }
        },
        _ => Value::None,
    }))
}
