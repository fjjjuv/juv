//! Specs PPS (`python:mod.f` · `node:mod.f` · `wasm:f.wasm:f` ·
//! `ruby:Mod.f` · `php:f` · `c:lib:sym[:ret]`) → enregistrement.
use crate::env::Env;
use crate::error::EvalError;
use crate::value::Value;

/// Tente une spec → `Some((nom_impl, localité))` si enregistrée
/// et liée. Localité explicite (I-4) : 1 = dll in-process `c:`,
/// 2 = `wasm:` sandboxé, 3 = runtimes managés via worker
/// (`java:`/`dotnet:`), 4 = scripts via worker (`python:`/`node:`/
/// `ruby:`/`php:`) — `pick` pèse le coût mesuré par cette classe.
pub(super) fn try_spec(
    env: &Env,
    spec: &str,
    params: &[String],
    line: u32,
) -> Result<Option<(String, u64)>, EvalError> {
    let any = Some("any".to_string());
    let bind = |env: &Env, imp: &str, loc: u64| {
        let l: &'static str = Box::leak(imp.to_string().into_boxed_str());
        env.set(imp, Value::Builtin(l));
        Some((imp.to_string(), loc))
    };
    crate::foreign::ext_mark();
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
                Ok(()) => Ok(bind(env, f, 4)),
                Err(_) => Ok(None), // indisponible → spec suivante
            };
        }
    }
    // `java:Mod.f` / `dotnet:Mod.f` — worker managé (localité 3).
    for lang in ["java", "dotnet"] {
        if let Some(mf) = spec.strip_prefix(&format!("{lang}:")) {
            let Some((m, f)) = mf.rsplit_once('.') else {
                return Err(EvalError::new(
                    format!("capable : spec {lang} = « {lang}:Mod.f »"),
                    line,
                ));
            };
            return match crate::langbridge::register_lang(
                env, lang, m, f, params, &any, line,
            ) {
                Ok(()) => Ok(bind(env, f, 3)),
                Err(_) => Ok(None),
            };
        }
    }
    if let Some(f) = spec.strip_prefix("php:") {
        return match crate::langbridge::register_lang(
            env, "php", "", f, params, &any, line,
        ) {
            Ok(()) => Ok(bind(env, f, 4)),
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
            Ok(()) => Ok(bind(env, f, 2)),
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
            Ok(miss) if miss.is_empty() => Ok(bind(env, sym, 1)),
            _ => Ok(None),
        };
    }
    Ok(None)
}
