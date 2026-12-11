//! Slices `c[a:b:step]` — Python semantics: negative bounds,
//! clamped, negative step reverses the order.

use crate::env::Env;
use crate::error::EvalError;
use crate::eval_expr::{eval_expr, Ctx};
use crate::value::Value;
use juv_gsp::NodeId;

/// Evaluates `obj[lo:hi:step]` on List and Str.
pub(crate) fn eval_slice(
    ctx: &Ctx,
    env: &Env,
    obj: NodeId,
    lo: Option<NodeId>,
    hi: Option<NodeId>,
    step: Option<NodeId>,
    line: u32,
) -> Result<Value, EvalError> {
    let target = eval_expr(ctx, env, obj)?;
    let lo = opt_int(ctx, env, lo, line)?;
    let hi = opt_int(ctx, env, hi, line)?;
    let step = opt_int(ctx, env, step, line)?.unwrap_or(1);
    if step == 0 {
        return Err(err(&juv_rt::terr!("zero step not allowed", "pas de slice nul"), line));
    }
    match target {
        Value::List(l) => {
            let items = l.lock().unwrap();
            let idxs = slice_indices(items.len() as i64, lo, hi, step);
            Ok(Value::list(
                idxs.iter().map(|&i| items[i as usize].clone()).collect(),
            ))
        }
        Value::Str(s) => {
            let chars: Vec<char> = s.chars().collect();
            let idxs = slice_indices(chars.len() as i64, lo, hi, step);
            Ok(Value::Str(
                idxs.iter().map(|&i| chars[i as usize]).collect(),
            ))
        }
        other => Err(err(
            &juv_rt::terr!("{} not sliceable", "{} non découpable", other.type_name()),
            line,
        )),
    }
}

fn opt_int(
    ctx: &Ctx,
    env: &Env,
    id: Option<NodeId>,
    line: u32,
) -> Result<Option<i64>, EvalError> {
    match id {
        None => Ok(None),
        Some(i) => match eval_expr(ctx, env, i)? {
            Value::Int(v) => Ok(Some(v)),
            other => Err(err(
                &juv_rt::terr!("slice bound must be int, not {}", "borne de slice doit être int, pas {}", other.type_name()),
                line,
            )),
        },
    }
}

/// Indices produced by `[lo:hi:step]` on a sequence of `n` elements.
/// Follows Python: negatives relative to `n`, bounds clamped.
pub(crate) fn slice_indices(n: i64, lo: Option<i64>, hi: Option<i64>, step: i64) -> Vec<i64> {
    let mut out = Vec::new();
    if step > 0 {
        // défaut : 0..n
        let mut a = lo.unwrap_or(0);
        let mut b = hi.unwrap_or(n);
        if a < 0 {
            a += n;
        }
        if b < 0 {
            b += n;
        }
        a = a.clamp(0, n);
        b = b.clamp(0, n);
        let mut i = a;
        while i < b {
            out.push(i);
            i += step;
        }
    } else {
        // défaut : n-1 .. -1 inclus (descente)
        let mut a = lo.unwrap_or(n - 1);
        if a < 0 {
            a += n;
        }
        a = a.clamp(-1, n - 1);
        // hi omis → -1 sentinelle (juv_rt::terr!("include index 0", "inclure l'index 0")) ; hi explicite
        // normalizes like a real index (`l[5:-1:-1]` → empty).
        let b = match hi {
            None => -1,
            Some(mut h) => {
                if h < 0 {
                    h += n;
                }
                h.clamp(-1, n - 1)
            }
        };
        let mut i = a;
        while i > b {
            out.push(i);
            i += step; // step < 0
        }
    }
    out
}

fn err(msg: &str, line: u32) -> EvalError {
    EvalError::new(msg, line)
}
