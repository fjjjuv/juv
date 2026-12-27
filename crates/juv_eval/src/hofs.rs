//! Fonctions d'ordre supérieur — `map`, `filter`, `reduce`,
//! `sorted(l, key)`. They CANNOT live in juv_rt: they
//! call back Juv functions (closures or named) → needs the
//! evaluation `Ctx`. Intercepted in `call_fn` before dispatch.

use crate::env::Env;
use crate::error::EvalError;
use crate::eval_expr::Ctx;
use crate::eval_stmt::call_fn;
use crate::value::Value;

/// `Some(result)` if `name` is a HOF handled here, `None` else (the
/// caller then dispatches to standard `call_builtin`).
pub fn call_hof(
    name: &str,
    args: &[Value],
    ctx: &Ctx,
    env: &Env,
    line: u32,
) -> Result<Option<Value>, EvalError> {
    match name {
        "map" | "filter" | "reduce" => hof(name, args, ctx, env, line).map(Some),
        // `sorted(l, key)` with 2 args only; `sorted(l)` → builtin.
        "sorted" if args.len() == 2 => hof(name, args, ctx, env, line).map(Some),
        // DX.2 : pmap/pfilter/retry/timeout/memoize (hofx.rs).
        _ => crate::hofx::call(name, args, ctx, env, line),
    }
}

fn hof(
    name: &str,
    args: &[Value],
    ctx: &Ctx,
    env: &Env,
    line: u32,
) -> Result<Value, EvalError> {
    match (name, args) {
        ("map", [f, it]) => {
            let items = crate::dunder::iterate(ctx, env, it, line, false)?;
            let mut out = Vec::with_capacity(items.len());
            for v in items {
                out.push(call_fn(ctx, env, f.clone(), vec![v], line)?);
            }
            Ok(Value::list(out))
        }
        ("filter", [f, it]) => {
            let items = crate::dunder::iterate(ctx, env, it, line, false)?;
            let mut out = Vec::new();
            for v in items {
                let keep = call_fn(ctx, env, f.clone(), vec![v.clone()], line)?.truthy();
                if keep {
                    out.push(v);
                }
            }
            Ok(Value::list(out))
        }
        ("reduce", [f, it, init]) => {
            let items = crate::dunder::iterate(ctx, env, it, line, false)?;
            let mut acc = init.clone();
            for v in items {
                acc = call_fn(ctx, env, f.clone(), vec![acc, v], line)?;
            }
            Ok(acc)
        }
        ("reduce", [f, it]) => {
            // no init: first element = acc
            let items = crate::dunder::iterate(ctx, env, it, line, false)?;
            let mut it2 = items.into_iter();
            let mut acc = it2
                .next()
                .ok_or_else(|| EvalError::new(juv_rt::terr!("reduce on empty iterable", "reduce sur itérable vide"), line))?;
            for v in it2 {
                acc = call_fn(ctx, env, f.clone(), vec![acc, v], line)?;
            }
            Ok(acc)
        }
        ("sorted", [it, key]) => {
            crate::hofsort::sorted_key(it, key, ctx, env, line)
        }
        _ => Err(EvalError::new(
            format!("{name} : arguments invalides ({})", args.len()),
            line,
        )),
    }
}
