//! Juv imports (T2) — `wasm_imp("f.wasm", "nom", f)`: a Juv
//! function serves as a host import to the module (bidirectional
//! interop). The caller's `(ctx, env)` are set thread-local by
//! `call_js` for the execution — direct `wasm::call` calls (tests)
//! → "out of context" refused.

use super::bin::V;
use super::run::Inst;
use crate::env::Env;
use crate::error::EvalError;
use crate::eval_expr::Ctx;
use crate::value::Value;
use std::cell::Cell;
use std::collections::BTreeMap;
use std::sync::{Mutex, OnceLock};

/// (file, import name) → callable Juv value.
static IMPS: OnceLock<Mutex<BTreeMap<(String, String), Value>>> =
    OnceLock::new();

thread_local! {
    /// (ctx, env) as pointers — lifetime bounded
    /// to the synchronized `foreign wasm:` call (no await).
    static CALLER: Cell<(usize, usize)> = const { Cell::new((0, 0)) };
}

/// `wasm_imp("f.wasm", "nom", f)` — registers `f` as
/// implémentation de l'import `nom` (module quelconque).
pub fn set_imp(path: &str, name: &str, f: &Value, line: u32)
    -> Result<Value, EvalError>
{
    if !matches!(f, Value::Func(_) | Value::Closure(_)
        | Value::Builtin(_))
    {
        return Err(EvalError::new(juv_rt::terr!("wasm_imp: function expected", "wasm_imp : fonction attendue"), line));
    }
    IMPS.get_or_init(|| Mutex::new(BTreeMap::new()))
        .lock().unwrap()
        .insert((path.to_string(), name.to_string()), f.clone());
    Ok(Value::None)
}

/// RAII guard of the (ctx, env) pair — `call_js` sets it before
/// `wasm::call`, `Drop` removes it whatever happens.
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

/// `host::call` lands here: `nom` registered for `st.path`?
/// `rt` = wasm type of the result (0 = none) — `arg_of` converts
/// the returned `Value` to the declared type.
pub fn call(st: &Inst, _md: &str, nm: &str, a: &[V], rt: u8)
    -> Result<Option<V>, String>
{
    let k = (st.path.clone(), nm.to_string());
    let f = IMPS.get()
        .and_then(|m| m.lock().unwrap().get(&k).cloned());
    let Some(f) = f else { return Ok(None) };
    let (c, e) = CALLER.with(|c| c.get());
    if c == 0 {
        return Err(juv_rt::terr!("wasm_imp: call outside Juv context", "wasm_imp : appel hors contexte Juv"));
    }
    // SAFETY: `enter` set valid `&`s of the caller; wasm
    // execution is synchronous — they live the whole call.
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
