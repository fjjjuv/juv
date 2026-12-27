//! "Masked task" HOFs (DX.2) — `pmap`/`pfilter` (cooperative
//! M2, ordre préservé), `retry`, `timeout` (deadline
//! pool), `memoize` (wrapped closure with dict cache).

use crate::env::Env;
use crate::error::EvalError;
use crate::eval_expr::Ctx;
use crate::eval_stmt::call_fn;
use crate::value::Value;

/// `Some` if `name` is handled here (called from `call_hof`).
pub fn call(
    name: &str,
    args: &[Value],
    ctx: &Ctx,
    env: &Env,
    line: u32,
) -> Result<Option<Value>, EvalError> {
    match (name, args) {
        ("pmap", [f, it]) => pmap(f, it, false, ctx, env, line).map(Some),
        ("pfilter", [f, it]) => pmap(f, it, true, ctx, env, line).map(Some),
        ("retry", [f, n]) => retry(f, n, &Value::Int(0), ctx, env, line).map(Some),
        ("retry", [f, n, d]) => retry(f, n, d, ctx, env, line).map(Some),
        ("timeout", [f, ms]) => timeout(f, ms, ctx, env, line).map(Some),
        ("memoize", [f]) => memoize(f, ctx, env, line).map(Some),
        _ => Ok(None),
    }
}

fn bad(name: &str, v: &Value, want: &str, line: u32) -> EvalError {
    EvalError::new(
        juv_rt::terr!("{name} expects {want}, not {}", "{name} attend {want}, pas {}", v.type_name()),
        line,
    )
}

/// `pmap(f, xs)`/`pfilter(f, xs)` — each call goes to the pool
/// (saturation → inline, same rule as `par`); result order
/// follows input. `f` shared between workers.
fn pmap(
    f: &Value,
    it: &Value,
    keep: bool,
    ctx: &Ctx,
    env: &Env,
    line: u32,
) -> Result<Value, EvalError> {
    let items = crate::dunder::iterate(ctx, env, it, line, false)?;
    let mut jobs = Vec::with_capacity(items.len());
    for v in items {
        let f2 = f.clone();
        let v2 = v.clone();
        // Safety: each Receiver is consumed below before
        // the return — `ctx`/`env` borrows stay valid.
        let h = unsafe {
            crate::pool::submit_scoped(move || call_fn(ctx, env, f2, vec![v2], line))
        };
        jobs.push((v, h));
    }
    let mut out = Vec::with_capacity(jobs.len());
    for (v, h) in jobs {
        let r = match h {
            Some(rx) => rx.recv().map_err(|_| {
                EvalError::new("pmap : worker du pool mort", line)
            })??,
            None => call_fn(ctx, env, f.clone(), vec![v.clone()], line)?,
        };
        if keep {
            if r.truthy() {
                out.push(v);
            }
        } else {
            out.push(r);
        }
    }
    Ok(Value::list(out))
}

/// `retry(f, n[, delay_ms])` — up to n attempts; the last
/// one's error propagates. `f` gets the try number (0-based).
fn retry(
    f: &Value,
    n: &Value,
    delay: &Value,
    ctx: &Ctx,
    env: &Env,
    line: u32,
) -> Result<Value, EvalError> {
    let (Value::Int(n), Value::Int(d)) = (n, delay) else {
        return Err(bad("retry", n, "(f, int[, int])", line));
    };
    let tries = (*n).max(1);
    let mut last = EvalError::new(juv_rt::terr!("retry: no attempt", "retry : aucune tentative"), line);
    for i in 0..tries {
        match call_fn(ctx, env, f.clone(), vec![Value::Int(i)], line) {
            Ok(v) => return Ok(v),
            Err(e) => {
                last = e;
                if *d > 0 && i + 1 < tries {
                    std::thread::sleep(std::time::Duration::from_millis(
                        (*d).min(60_000) as u64,
                    ));
                }
            }
        }
    }
    Err(last)
}

/// `timeout(f, ms)` — cooperative deadline: checked on each
/// function call and loop iteration (no hard
/// preemption — `f` stops at the next checkpoint).
fn timeout(
    f: &Value,
    ms: &Value,
    ctx: &Ctx,
    env: &Env,
    line: u32,
) -> Result<Value, EvalError> {
    let Value::Int(ms) = ms else {
        return Err(bad("timeout", ms, "(f, int)", line));
    };
    let prev = crate::deadline::arm((*ms).max(0) as u64);
    let r = call_fn(ctx, env, f.clone(), Vec::new(), line);
    crate::deadline::restore(prev);
    r
}

/// `memoize(f)` → wrapped closure: dict cache on the `args`
/// key (debug repr — deterministic, covers all types).
/// The wrapper lives in the closure registry (`Memo` body:
/// `__memo_f` = internal fn, `__memo_c` = cache dict in the
/// capturé).
fn memoize(f: &Value, ctx: &Ctx, env: &Env, line: u32) -> Result<Value, EvalError> {
    if !matches!(f, Value::Func(_) | Value::Closure(_) | Value::Builtin(_)) {
        return Err(bad("memoize", f, "fn", line));
    }
    let cap = env.child();
    cap.set("__memo_f", f.clone());
    cap.set("__memo_c", Value::dict(Default::default()));
    Ok(Value::Closure(ctx.rt.closure_register(
        crate::closures::ClosureDef {
            params: Vec::new(),
            body: crate::closures::ClosureBody::Memo,
            env: cap,
        },
    )))
}
