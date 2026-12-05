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
        _ => Ok(None),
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
            // Décoré : (clé, index, item) → tri stable par clé mixte
            let items = iter_items(it, line, false)?;
            let mut decorated = Vec::with_capacity(items.len());
            for (i, v) in items.into_iter().enumerate() {
                let k = call_fn(ctx, env, key.clone(), vec![v.clone()], line)?;
                decorated.push((k, i, v));
            }
            decorated.sort_by(|a, b| {
                crate::hofs::cmp_keys(&a.0, &b.0).then(a.1.cmp(&b.1))
            });
            Ok(Value::list(decorated.into_iter().map(|d| d.2).collect()))
        }
        _ => Err(EvalError::new(
            format!("{name} : arguments invalides ({})", args.len()),
            line,
        )),
    }
}

/// Ordre total mixte pour les clés de tri : nombres < chaînes < autres
/// (cohérent avec `sorted` de juv_rt).
pub fn cmp_keys(a: &Value, b: &Value) -> std::cmp::Ordering {
    use std::cmp::Ordering::*;
    let rank = |v: &Value| match v {
        Value::Int(_) | Value::Float(_) => 0,
        Value::Str(_) => 1,
        _ => 2,
    };
    let (ra, rb) = (rank(a), rank(b));
    if ra != rb {
        return ra.cmp(&rb);
    }
    match (a, b) {
        (Value::Int(x), Value::Int(y)) => x.cmp(y),
        (Value::Int(x), Value::Float(y)) => (*x as f64).partial_cmp(y).unwrap_or(Equal),
        (Value::Float(x), Value::Int(y)) => x.partial_cmp(&(*y as f64)).unwrap_or(Equal),
        (Value::Float(x), Value::Float(y)) => x.partial_cmp(y).unwrap_or(Equal),
        (Value::Str(x), Value::Str(y)) => x.cmp(y),
        _ => Equal,
    }
}
