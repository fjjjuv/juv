//! while/for/range — loop iteration and else-clauses.

use super::*;

pub(crate) fn run_while(
    ctx: &Ctx,
    env: &Env,
    cond: NodeId,
    body: &[NodeId],
    else_: &[NodeId],
) -> Result<Flow, EvalError> {
    let mut broke = false;
    while eval_expr(ctx, env, cond)?.truthy() {
        if crate::deadline::hit() {
            return Err(EvalError::new("délai dépassé (timeout)", 0));
        }
        match run_block(ctx, env, body)? {
            Flow::Normal(_) | Flow::Continue => {}
            Flow::Break => {
                broke = true;
                break;
            }
            f => return Ok(f), // Return | TailCall: propagate as-is
        }
    }
    // `while...else` — runs if the loop ended without break
    if !broke && !else_.is_empty() {
        return run_block(ctx, env, else_);
    }
    Ok(Flow::Normal(Value::None))
}

pub(crate) fn run_for(
    ctx: &Ctx,
    env: &Env,
    vars: &[String],
    iter: NodeId,
    body: &[NodeId],
    else_: &[NodeId],
) -> Result<Flow, EvalError> {
    let line = ctx.g.get(iter).line;
    // `for i in range(...)`: iterates LAZILY — inline `range` doesn't
    // materialize (2M elements = 98 MiB measured; here = 0).
    // `x = range(n)` stays a list (semantics unchanged elsewhere).
    if let Some((start, stop, step)) = range_call(ctx, env, iter)? {
        if step == 0 {
            return Err(EvalError::new(juv_rt::terr!("range: zero step", "range: step nul"), line));
        }
        let mut broke = false;
        let mut i = start;
        while if step > 0 { i < stop } else { i > stop } {
            if crate::deadline::hit() {
                return Err(EvalError::new("délai dépassé (timeout)", line));
            }
            bind_vars(env, vars, Value::Int(i), line, false)?;
            match run_block(ctx, env, body)? {
                Flow::Normal(_) | Flow::Continue => {}
                Flow::Break => {
                    broke = true;
                    break;
                }
                f => return Ok(f),
            }
            let Some(ni) = i.checked_add(step) else { break };
            i = ni;
        }
        if !broke && !else_.is_empty() {
            return run_block(ctx, env, else_);
        }
        return Ok(Flow::Normal(Value::None));
    }
    let v = eval_expr(ctx, env, iter)?;
    let items = crate::dunder::iterate(ctx, env, &v, line, vars.len() > 1)?;
    let mut broke = false;
    for item in items {
        // Loop variables are bound in the CURRENT scope:
        // they persist after the loop (Python-family semantics).
        if crate::deadline::hit() {
            return Err(EvalError::new("délai dépassé (timeout)", line));
        }
        bind_vars(env, vars, item, line, false)?;
        match run_block(ctx, env, body)? {
            Flow::Normal(_) | Flow::Continue => {}
            Flow::Break => {
                broke = true;
                break;
            }
            f => return Ok(f), // Return | TailCall: propagate as-is
        }
    }
    // `for...else` — runs if the loop ended without break
    if !broke && !else_.is_empty() {
        return run_block(ctx, env, else_);
    }
    Ok(Flow::Normal(Value::None))
}

/// Is `iter` a direct `range(a[,b[,s]])` call with int args?
/// Returns `(start, stop, step)` — an inline range call in a
/// `for` is lazy (the hot case; elsewhere `range` = list).
pub(crate) fn range_call(
    ctx: &Ctx,
    env: &Env,
    iter: NodeId,
) -> Result<Option<(i64, i64, i64)>, EvalError> {
    let NodeKind::Call { func, args } = ctx.g.kind(iter) else {
        return Ok(None);
    };
    let NodeKind::Ident(n) = ctx.g.kind(*func) else {
        return Ok(None);
    };
    if n != "range" {
        return Ok(None);
    }
    let mut is = Vec::with_capacity(args.len());
    for a in args {
        match eval_expr(ctx, env, *a)? {
            Value::Int(i) => is.push(i),
            _ => return Ok(None),
        }
    }
    Ok(match is.len() {
        1 => Some((0, is[0], 1)),
        2 => Some((is[0], is[1], 1)),
        3 => Some((is[0], is[1], is[2])),
        _ => None,
    })
}

