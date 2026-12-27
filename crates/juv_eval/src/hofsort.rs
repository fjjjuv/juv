//! `sorted` — the three forms: `sorted(l)` (juv_rt builtin,
//! strict homogeneous), `sorted(l, key)` (positional, decorated
//! stable sort) and `sorted(l, key=f, reverse=b)` (kwargs, routed
//! from `call_fn_named` — builtins have no name table).

use crate::env::Env;
use crate::error::EvalError;
use crate::eval_expr::Ctx;
use crate::eval_stmt::call_fn;
use crate::value::Value;

/// `sorted(l, key)` — positional form (2 args) from `call_hof`.
pub fn sorted_key(
    it: &Value,
    key: &Value,
    ctx: &Ctx,
    env: &Env,
    line: u32,
) -> Result<Value, EvalError> {
    // Decorated: (key, index, item) → stable sort by mixed
    let items = crate::dunder::iterate(ctx, env, it, line, false)?;
    let mut decorated = Vec::with_capacity(items.len());
    for (i, v) in items.into_iter().enumerate() {
        let k = call_fn(ctx, env, key.clone(), vec![v.clone()], line)?;
        decorated.push((k, i, v));
    }
    decorated.sort_by(|a, b| cmp_keys(&a.0, &b.0).then(a.1.cmp(&b.1)));
    Ok(Value::list(decorated.into_iter().map(|d| d.2).collect()))
}

/// `sorted(l, key=f, reverse=b)` — kwargs. `key` = tri décoré
/// stable; `reverse` = post-sort reversal (same semantics as
/// Python: stable sort then reversed).
pub fn sorted_named(
    args: &[Value],
    named: &[(String, Value)],
    ctx: &Ctx,
    env: &Env,
    line: u32,
) -> Result<Value, EvalError> {
    let mut key = None;
    let mut rev = false;
    for (n, v) in named {
        match n.as_str() {
            "key" => key = Some(v.clone()),
            "reverse" => rev = v.truthy(),
            _ => {
                return Err(EvalError::new(
                    juv_rt::terr!("sorted: unknown kwarg '{n}'", "sorted : kwarg inconnu '{n}'"),
                    line,
                ));
            }
        }
    }
    let [it] = args else {
        return Err(EvalError::new(
            juv_rt::terr!("sorted expects 1 positional arg + key/reverse kwargs", "sorted attend 1 arg positionnel + kwargs key/reverse"),
            line,
        ));
    };
    let mut out: Vec<Value> = match key {
        // No key: delegate to the `sorted(l)` builtin — single
        // source of truth for strict homogeneous sorting.
        None => {
            let v = call_fn(
                ctx,
                env,
                Value::Builtin("sorted".into()),
                vec![it.clone()],
                line,
            )?;
            let Value::List(l) = v else {
                return Err(EvalError::new(juv_rt::terr!("sorted: unexpected result", "sorted : résultat inattendu"), line));
            };
            let out = l.lock().unwrap().clone();
            out
        }
        Some(k) => {
            let items = crate::dunder::iterate(ctx, env, it, line, false)?;
            let mut decorated = Vec::with_capacity(items.len());
            for (i, v) in items.into_iter().enumerate() {
                let kk = call_fn(ctx, env, k.clone(), vec![v.clone()], line)?;
                decorated.push((kk, i, v));
            }
            decorated
                .sort_by(|a, b| cmp_keys(&a.0, &b.0).then(a.1.cmp(&b.1)));
            decorated.into_iter().map(|d| d.2).collect()
        }
    };
    if rev {
        out.reverse();
    }
    Ok(Value::list(out))
}

/// Mixed total order for sort keys: numbers < strings < others
/// (consistent with juv_rt's `sorted`).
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
