//! Iteration items, pattern binding, unpacking + DepthGuard.

use super::*;

/// Materializes an iterable into items (snapshot → safe iteration
/// even if the body mutates the collection). `want_pairs`: `for k, v in d`
/// iterates dict pairs (sorted by key — guaranteed determinism).
pub(crate) fn iter_items(
    v: &Value,
    line: u32,
    want_pairs: bool,
) -> Result<Vec<Value>, EvalError> {
    match v {
        Value::List(l) => Ok(l.lock().unwrap().clone()),
        Value::Str(s) => Ok(s.chars().map(|c| Value::Str(c.to_string())).collect()),
        Value::Dict(d) => {
            let m = d.lock().unwrap();
            if want_pairs {
                Ok(m.iter()
                    .map(|(k, v)| Value::list(vec![k.to_value(), v.clone()]))
                    .collect())
            } else {
                Ok(m.keys().map(|k| k.to_value()).collect())
            }
        }
        Value::Set(s) => {
            if want_pairs {
                return Err(EvalError::new(
                    juv_rt::terr!("unpacking a set (not pair-ordered)", "dépaquetage sur set (non ordonné par paires)"),
                    line,
                ));
            }
            Ok(s.lock().unwrap().iter().map(|k| k.to_value()).collect())
        }
        other => Err(EvalError::new(
            juv_rt::terr!("iteration on non-iterable ({})", "itération sur non-itérable ({})", other.type_name()),
            line,
        )),
    }
}

/// Binds 1 var → value, or n vars → list unpacking.
/// `set`: binds in the current frame (`for` var — persists after
/// the loop). `assign`: walks to the owning scope (`a, b = v`,
/// like `x = v` — updates a var defined higher up).
pub(crate) fn bind_vars(
    env: &Env,
    vars: &[String],
    item: Value,
    line: u32,
    assign: bool,
) -> Result<(), EvalError> {
    let bind = |env: &Env, n: &str, v: Value| {
        if assign {
            env.assign(n, v);
        } else {
            env.set(n, v);
        }
    };
    if vars.len() == 1 {
        bind(env, &vars[0], item);
        return Ok(());
    }
    match item {
        Value::List(l) => {
            let items = l.lock().unwrap();
            if items.len() != vars.len() {
                return Err(EvalError::new(
                    juv_rt::terr!(
                        "unpacking: {} vars for {} elements", "dépaquetage : {} vars pour {} éléments",
                        vars.len(),
                        items.len()
                    ),
                    line,
                ));
            }
            for (n, v) in vars.iter().zip(items.iter()) {
                bind(env, n, v.clone());
            }
            Ok(())
        }
        other => Err(EvalError::new(
            juv_rt::terr!("unpacking non-list ({})", "dépaquetage sur non-liste ({})", other.type_name()),
            line,
        )),
    }
}

/// `a, b = v` — dépaquetage en statement.
pub(crate) fn run_unpack(
    ctx: &Ctx,
    env: &Env,
    names: &[String],
    value: NodeId,
    line: u32,
) -> Result<Flow, EvalError> {
    let v = eval_expr(ctx, env, value)?;
    bind_vars(env, names, v, line, true)?;
    Ok(Flow::Normal(Value::None))
}

/// Max nested call depth per thread.
/// (The module runs on a 512 MiB-stack thread — see run_module.
/// arm64-debug frames are ~2-3× fatter than x86_64: 128 MiB
/// overflowed before the 5000-depth guard on macOS runners.)
/// In debug, eval frames are fat: ~5-8 KiB/level.)
#[cfg(debug_assertions)]
const MAX_DEPTH: u32 = 5000;
#[cfg(not(debug_assertions))]
const MAX_DEPTH: u32 = 16000;

thread_local! {
    static DEPTH: std::cell::Cell<u32> = const { std::cell::Cell::new(0) };
}

/// RAII: decrements the counter on scope exit.
pub(crate) struct DepthGuard;

impl DepthGuard {
    pub(crate) fn enter(line: u32) -> Result<Self, EvalError> {
        DEPTH.with(|d| {
            let v = d.get() + 1;
            d.set(v);
            if v > MAX_DEPTH {
                d.set(v - 1);
                Err(EvalError::new(
                    juv_rt::terr!("recursion too deep (max {MAX_DEPTH})", "récursion trop profonde (max {MAX_DEPTH})"),
                    line,
                ))
            } else {
                Ok(DepthGuard)
            }
        })
    }
}

impl Drop for DepthGuard {
    fn drop(&mut self) {
        DEPTH.with(|d| d.set(d.get().saturating_sub(1)));
    }
}
