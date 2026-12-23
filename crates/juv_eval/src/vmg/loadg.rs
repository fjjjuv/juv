//! `fast_builtin` + `loadg` — split from vmg.rs (<=150 lines).

use crate::env::{vgen, Env};
use crate::error::EvalError;
use crate::eval_expr::Ctx;
use crate::value::Value;
use crate::vm::{err, Compiled, Fr};
use std::sync::atomic::Ordering;


/// `Builtin` pur → dispatch `juv_rt` direct ? Les noms interceptés
/// by `call_fn` (HOF/caps/shm/wasm…) and `any_ext` keep the
/// chemin complet.
pub(crate) fn fast_builtin(nm: &str, n: usize, args: &[Value]) -> bool {
    if crate::foreign::any_ext() {
        return false;
    }
    match nm {
        "capable" | "shm_init" | "shm_put" | "shm_get" | "shm_getlist"
        | "shm_close" | "shm_refs" | "shm_free"
        | "shm_put_t" | "shm_get_t" | "shm_sweep"
        | "shm_tptr" | "shm_tinfo"
        | "wasm_read" | "wasm_write" | "wasm_setg" | "wasm_imp"
        | "refondre" | "getattr" | "setattr" | "hasattr" | "isinstance"
        | "jget" | "jdel" | "jset" | "jadd" | "jtypeof"
        | "type" | "map" | "filter" | "reduce"
        | "pmap" | "pfilter" | "retry" | "timeout" | "memoize" => false,
        "sorted" => n != 2, // `sorted(l, key)` with 2 args = HOF
        "str" | "print" => {
            // dunder when an arg is an Object
            !args.iter().any(|a| matches!(a, Value::Object(_)))
        }
        _ => true,
    }
}

/// `LoadG(n)`: hot cache (2 atomic loads + ptr_eq) when the
/// global is a fn — else chained lookup then arming.
pub(crate) fn loadg(
    ctx: &Ctx,
    cenv: &Env,
    c: &Compiled,
    i: usize,
    fr: &mut Fr,
    line: u32,
) -> Result<(), EvalError> {
    let g = c.ic_gen[i].load(Ordering::Acquire);
    if g != 0 && g == vgen() && cenv.same_env(&c.home) {
        let p = c.ic_val[i].load(Ordering::Relaxed);
        let v = match p >> 32 {
            1 => Value::Func(p as u32),
            _ => Value::Closure(p as u32),
        };
        fr.push(v);
        return Ok(());
    }
    let nm = &c.names[i];
    let g0 = vgen();
    let x = cenv.get(nm).or_else(|| ctx.resolve.get(nm).cloned())
        .ok_or_else(|| {
            // D1 — "did you mean" sur tout l'espace visible.
            let mut cands = cenv.names();
            cands.extend(ctx.resolve.keys().cloned());
            let e = err(&juv_rt::terr!("unknown name '{nm}'", "nom inconnu '{nm}'"), line);
            crate::suggest::hint(e, nm, cands)
        })?;
    // Arms the cache under `home` only; `g0` re-read BEFORE the
    // lookup → a concurrent write invalidates outright.
    if cenv.same_env(&c.home) {
        let p = match &x {
            Value::Func(i) => 1u64 << 32 | *i as u64,
            Value::Closure(ci) => 2u64 << 32 | *ci as u64,
            _ => 0,
        };
        if p != 0 {
            c.ic_val[i].store(p, Ordering::Relaxed);
            c.ic_gen[i].store(g0, Ordering::Release);
        }
    }
    fr.push(x);
    Ok(())
}
