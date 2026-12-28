//! `call_fn`/`call_fn_named` — Value calls: builtins, closures,
//! fns, classes, dict-methods. Trampoline lives in `callframe`.

use super::*;
use super::callframe::call_func;

mod builtin;
mod shm;
mod stateb;
mod wasmcall;

/// Calls a value: builtin or user function.
pub(crate) fn call_fn(
    ctx: &Ctx,
    env: &Env,
    f: Value,
    args: Vec<Value>,
    line: u32,
) -> Result<Value, EvalError> {
    call_fn_named(ctx, env, f, args, Vec::new(), line)
}

/// Call with named args (`f(x=1)`) — positional first,
/// then named bound by the Func arm (error on builtin/lambda).
pub(crate) fn call_fn_named(
    ctx: &Ctx,
    env: &Env,
    f: Value,
    args: Vec<Value>,
    named: Vec<(String, Value)>,
    line: u32,
) -> Result<Value, EvalError> {
    // DX.2 — deadline `timeout(f, ms)` : vérifiée aux points de
    // checkpoint (call + loop). One atomic load ~1ns.
    if crate::deadline::hit() {
        return Err(EvalError::new("délai dépassé (timeout)", line));
    }
    // `sorted` accepts `key`/`reverse` as kwargs — routed to
    // `hofs::sorted_named` (the builtin has no name table).
    if !named.is_empty()
        && matches!(&f, Value::Builtin(n) if *n == "sorted")
    {
        return crate::hofsort::sorted_named(&args, &named, ctx, env, line);
    }
    // Kwargs: Func, BoundFn (Closure) and Class accept them;
    // inner arms handle it (lambda → explicit error).
    if !named.is_empty()
        && !matches!(
            f,
            Value::Func(_) | Value::Class(_) | Value::Closure(_)
        )
    {
        return Err(EvalError::new(
            juv_rt::terr!("kwargs on {}", "kwargs sur {}", f.type_name()),
            line,
        ));
    }
    match f {
        Value::Builtin(name) => builtin::call(ctx, env, &name, args, line),
        Value::Closure(i) => {
            let _guard = DepthGuard::enter(line)?;
            let Some((params, body, cap)) = ctx.rt.closure_get(i) else {
                return Err(EvalError::new("closure expirée (graphe rechargé)", line));
            };
            match body {
                // executed `def` — same path as a Func, but with
                // the captured env as home (real lexical scope).
                crate::closures::ClosureBody::BoundFn(j) => {
                    // per-instance `state:`: key = fn|closure_idx.
                    call_func(
                        ctx,
                        env,
                        j,
                        args,
                        named,
                        line,
                        Some(cap),
                        j as u64 | ((i as u64 + 1) << 32),
                    )
                }
                crate::closures::ClosureBody::Memo => {
                    //  — dict cache on the
                    // debug-repr args key (see hofx).
                    let Some(inner) = cap.get("__memo_f") else {
                        return Err(EvalError::new(juv_rt::terr!("memoize without fn", "memoize sans fn"), line));
                    };
                    let Some(Value::Dict(cache)) = cap.get("__memo_c") else {
                        return Err(EvalError::new(juv_rt::terr!("memoize without cache", "memoize sans cache"), line));
                    };
                    let key = format!("{args:?}");
                    if let Some(v) = cache.lock().unwrap().get(&crate::value::memo_key(&key)) {
                        return Ok(v.clone());
                    }
                    let v = call_fn(ctx, env, inner, args, line)?;
                    cache.lock().unwrap().insert(crate::value::memo_key(&key), v.clone());
                    return Ok(v);
                }
                crate::closures::ClosureBody::Lambda(body) => {
                    if !named.is_empty() {
                        return Err(EvalError::new(juv_rt::terr!("kwargs on lambda", "kwargs sur lambda"), line));
                    }
                    if args.len() != params.len() {
                        return Err(EvalError::new(
                            juv_rt::terr!(
                                "lambda expects {} args, got {}", "lambda attend {} args, reçu {}",
                                params.len(),
                                args.len()
                            ),
                            line,
                        ));
                    }
                    // Lexical scope: the body evaluates in the env
                    // CAPTURÉ.
                    let scope = cap.child_scope();
                    for (p, a) in params.iter().zip(args) {
                        scope.set(p, a);
                    }
                    match eval_expr(ctx, &scope, body) {
                        // `expr?` reaching the lambda boundary → none
                        Err(e) if e.propagate => Ok(Value::None),
                        r => r,
                    }
                }
            }
        }
        Value::Func(i) => {
            // Same guard counting as the Closure arm: two
            // entries per level (here + `call_func_in`) — else
            // non-tail recursion blows the stack before 5000.
            let _guard = DepthGuard::enter(line)?;
            call_func(ctx, env, i, args, named, line, None, i as u64)
        }
        Value::Class(i) => {
            // `C(args)` — instanciation (+ init si défini)
            crate::eval_class::instantiate(ctx, env, i, args, named, line)
        }
        // remote object handle → `__call__` on the worker (M7)
        Value::Dict(d) => match crate::fobj::call_method(
            &Value::Dict(d), "__call__", &args, &named, line,
        ) {
            Some(r) => r,
            None => Err(EvalError::new(juv_rt::terr!("dict not callable", "dict non appelable"), line)),
        },
        o @ Value::Object(_) => crate::dunder2::obj_call(ctx, env, o, args, named, line),
        other => Err(EvalError::new(
            juv_rt::terr!("{} not callable", "{} non appelable", other.type_name()),
            line,
        )),
    }
}
