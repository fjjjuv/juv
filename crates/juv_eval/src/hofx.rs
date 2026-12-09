//! HOFs « tâches masquées » (DX.2) — `pmap`/`pfilter` (pool
//! M2, ordre préservé), `retry`, `timeout` (deadline
//! coopérative), `memoize` (closure emballée à cache dict).

use crate::env::Env;
use crate::error::EvalError;
use crate::eval_expr::Ctx;
use crate::eval_stmt::{call_fn, iter_items};
use crate::value::Value;

/// `Some` si `name` est géré ici (appelé depuis `call_hof`).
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
        format!("{name} attend {want}, pas {}", v.type_name()),
        line,
    )
}

/// `pmap(f, xs)`/`pfilter(f, xs)` — chaque appel part au pool
/// (saturation → inline, même règle que `par`) ; l'ordre des
/// résultats suit l'entrée. `f` partagé entre workers.
fn pmap(
    f: &Value,
    it: &Value,
    keep: bool,
    ctx: &Ctx,
    env: &Env,
    line: u32,
) -> Result<Value, EvalError> {
    let items = iter_items(it, line, false)?;
    let mut jobs = Vec::with_capacity(items.len());
    for v in items {
        let f2 = f.clone();
        let v2 = v.clone();
        // Safety : chaque Receiver est consommé ci-dessous avant
        // le retour — `ctx`/`env` restent empruntés valides.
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

/// `retry(f, n[, delay_ms])` — jusqu'à n tentatives ; l'erreur de
/// la dernière remonte. `f` reçoit le n° d'essai (0-based).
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
    let mut last = EvalError::new("retry : aucune tentative", line);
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

/// `timeout(f, ms)` — deadline coopérative : vérifiée à chaque
/// appel de fonction et itération de boucle (pas de préemption
/// brutale — `f` s'arrête au prochain point de contrôle).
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

/// `memoize(f)` → closure emballée : cache dict sur la clé
/// `args` (repr debug — déterministe, couvre tous les types).
/// L'enveloppe vit dans le registre des closures (corps `Memo` :
/// `__memo_f` = fn interne, `__memo_c` = dict cache dans l'env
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
