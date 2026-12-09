//! `sorted` — les trois formes : `sorted(l)` (builtin juv_rt,
//! homogène strict), `sorted(l, key)` (positionnel, tri décoré
//! stable) et `sorted(l, key=f, reverse=b)` (kwargs, routé depuis
//! `call_fn_named` — les builtins n'ont pas de table de noms).

use crate::env::Env;
use crate::error::EvalError;
use crate::eval_expr::Ctx;
use crate::eval_stmt::{call_fn, iter_items};
use crate::value::Value;

/// `sorted(l, key)` — forme positionnelle (2 args) depuis `call_hof`.
pub fn sorted_key(
    it: &Value,
    key: &Value,
    ctx: &Ctx,
    env: &Env,
    line: u32,
) -> Result<Value, EvalError> {
    // Décoré : (clé, index, item) → tri stable par clé mixte
    let items = iter_items(it, line, false)?;
    let mut decorated = Vec::with_capacity(items.len());
    for (i, v) in items.into_iter().enumerate() {
        let k = call_fn(ctx, env, key.clone(), vec![v.clone()], line)?;
        decorated.push((k, i, v));
    }
    decorated.sort_by(|a, b| cmp_keys(&a.0, &b.0).then(a.1.cmp(&b.1)));
    Ok(Value::list(decorated.into_iter().map(|d| d.2).collect()))
}

/// `sorted(l, key=f, reverse=b)` — kwargs. `key` = tri décoré
/// stable ; `reverse` = inversion post-tri (même sémantique que
/// Python : tri stable puis retourné).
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
                    format!("sorted : kwarg inconnu '{n}'"),
                    line,
                ));
            }
        }
    }
    let [it] = args else {
        return Err(EvalError::new(
            "sorted attend 1 arg positionnel + kwargs key/reverse",
            line,
        ));
    };
    let mut out: Vec<Value> = match key {
        // Pas de key : délègue au builtin `sorted(l)` — une seule
        // source de vérité pour le tri homogène strict.
        None => {
            let v = call_fn(
                ctx,
                env,
                Value::Builtin("sorted".into()),
                vec![it.clone()],
                line,
            )?;
            let Value::List(l) = v else {
                return Err(EvalError::new("sorted : résultat inattendu", line));
            };
            let out = l.lock().unwrap().clone();
            out
        }
        Some(k) => {
            let items = iter_items(it, line, false)?;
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
