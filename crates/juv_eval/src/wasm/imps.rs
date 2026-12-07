//! Imports Juv (T2) — `wasm_imp("f.wasm", "nom", f)` : une
//! fonction Juv sert d'import hôte au module (interop
//! bidirectionnelle). `(ctx, env)` de l'appelant sont posés en
//! thread-local par `call_js` le temps de l'exécution — appels
//! directs `wasm::call` (tests) → « hors contexte » refusé.

use super::bin::V;
use super::run::Inst;
use crate::env::Env;
use crate::error::EvalError;
use crate::eval_expr::Ctx;
use crate::value::Value;
use std::cell::Cell;
use std::collections::BTreeMap;
use std::sync::{Mutex, OnceLock};

/// (fichier, nom import) → valeur appelable Juv.
static IMPS: OnceLock<Mutex<BTreeMap<(String, String), Value>>> =
    OnceLock::new();

thread_local! {
    /// (ctx, env) sous forme de pointeurs — durée de vie bornée
    /// à l'appel `foreign wasm:` synchronisé (aucun await).
    static CALLER: Cell<(usize, usize)> = const { Cell::new((0, 0)) };
}

/// `wasm_imp("f.wasm", "nom", f)` — enregistre `f` comme
/// implémentation de l'import `nom` (module quelconque).
pub fn set_imp(path: &str, name: &str, f: &Value, line: u32)
    -> Result<Value, EvalError>
{
    if !matches!(f, Value::Func(_) | Value::Closure(_)
        | Value::Builtin(_))
    {
        return Err(EvalError::new("wasm_imp : fonction attendue", line));
    }
    IMPS.get_or_init(|| Mutex::new(BTreeMap::new()))
        .lock().unwrap()
        .insert((path.to_string(), name.to_string()), f.clone());
    Ok(Value::None)
}

/// Garde RAII du couple (ctx, env) — `call_js` le pose avant
/// `wasm::call`, `Drop` le retire quoi qu'il arrive.
pub struct Guard;

pub fn enter(ctx: &Ctx, env: &Env) -> Guard {
    CALLER.with(|c| {
        c.set((ctx as *const Ctx as usize, env as *const Env as usize))
    });
    Guard
}

impl Drop for Guard {
    fn drop(&mut self) {
        CALLER.with(|c| c.set((0, 0)));
    }
}

/// `host::call` retombe ici : `nom` enregistré pour `st.path` ?
/// `rt` = type wasm du résultat (0 = aucun) — `arg_of` convertit
/// le `Value` retourné vers le type déclaré.
pub fn call(st: &Inst, _md: &str, nm: &str, a: &[V], rt: u8)
    -> Result<Option<V>, String>
{
    let k = (st.path.clone(), nm.to_string());
    let f = IMPS.get()
        .and_then(|m| m.lock().unwrap().get(&k).cloned());
    let Some(f) = f else { return Ok(None) };
    let (c, e) = CALLER.with(|c| c.get());
    if c == 0 {
        return Err("wasm_imp : appel hors contexte Juv".into());
    }
    // SAFETY : `enter` a posé des `&` valides de l'appelant ;
    // l'exécution wasm est synchrone — elles vivent tout l'appel.
    let (ctx, env) =
        unsafe { (&*(c as *const Ctx), &*(e as *const Env)) };
    let jargs = a.iter().map(|v| match v {
        V::I32(i) => Value::Int(*i as i64),
        V::I64(i) => Value::Int(*i),
        V::F32(x) => Value::Float(*x as f64),
        V::F64(x) => Value::Float(*x),
    }).collect();
    let out = crate::eval_stmt::call_fn(ctx, env, f, jargs, 0)
        .map_err(|er| format!("wasm_imp « {nm} » : {}", er.msg))?;
    if rt == 0 {
        return Ok(Some(V::I32(0))); // résultat ignoré
    }
    super::run3::arg_of(&out, rt).map(Some)
}
