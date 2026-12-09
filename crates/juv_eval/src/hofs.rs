//! Fonctions d'ordre supérieur — `map`, `filter`, `reduce`,
//! `sorted(l, key)`. Elles ne peuvent PAS vivre dans juv_rt : elles
//! rappellent des fonctions Juv (closures ou nommées) → besoin du
//! `Ctx` d'évaluation. Interceptées dans `call_fn` avant le dispatch.

use crate::env::Env;
use crate::error::EvalError;
use crate::eval_expr::Ctx;
use crate::eval_stmt::{call_fn, iter_items};
use crate::value::Value;

/// `Some(result)` si `name` est un HOF géré ici, `None` sinon (le
/// caller dispatche alors vers `call_builtin` standard).
pub fn call_hof(
    name: &str,
    args: &[Value],
    ctx: &Ctx,
    env: &Env,
    line: u32,
) -> Result<Option<Value>, EvalError> {
    match name {
        "map" | "filter" | "reduce" => hof(name, args, ctx, env, line).map(Some),
        // `sorted(l, key)` à 2 args seulement ; `sorted(l)` → builtin.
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
            let items = iter_items(it, line, false)?;
            let mut out = Vec::with_capacity(items.len());
            for v in items {
                out.push(call_fn(ctx, env, f.clone(), vec![v], line)?);
            }
            Ok(Value::list(out))
        }
        ("filter", [f, it]) => {
            let items = iter_items(it, line, false)?;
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
            let items = iter_items(it, line, false)?;
            let mut acc = init.clone();
            for v in items {
                acc = call_fn(ctx, env, f.clone(), vec![acc, v], line)?;
            }
            Ok(acc)
        }
        ("reduce", [f, it]) => {
            // sans init : premier élément = acc
            let items = iter_items(it, line, false)?;
            let mut it2 = items.into_iter();
            let mut acc = it2
                .next()
                .ok_or_else(|| EvalError::new("reduce sur itérable vide", line))?;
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
