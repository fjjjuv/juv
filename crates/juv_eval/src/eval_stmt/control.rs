//! if/match — pattern destructuring.

use super::*;

pub(crate) fn run_if(
    ctx: &Ctx,
    env: &Env,
    arms: &[NodeId],
    else_: &[NodeId],
) -> Result<Flow, EvalError> {
    for &arm in arms {
        if let NodeKind::Arm { cond, body } = ctx.g.kind(arm) {
            if eval_expr(ctx, env, *cond)?.truthy() {
                return run_block(ctx, env, body);
            }
        }
    }
    if !else_.is_empty() {
        return run_block(ctx, env, else_);
    }
    Ok(Flow::Normal(Value::None))
}

/// `match subject:` — first matching case wins (source order).
/// The pattern is an expr: `_` wildcard, ident = capture, list =
/// déstructuration récursive, autre = égalité littérale.
pub(crate) fn run_match(
    ctx: &Ctx,
    env: &Env,
    subject: NodeId,
    arms: &[NodeId],
    line: u32,
) -> Result<Flow, EvalError> {
    let v = eval_expr(ctx, env, subject)?;
    for &arm in arms {
        let NodeKind::MatchArm { pat, guard, body } = ctx.g.kind(arm) else {
            continue;
        };
        // Arm scope: captures live there (visible to the guard
        // and the body), discarded afterwards.
        let scope = env.child();
        if !match_pattern(ctx, &scope, *pat, &v, line)? {
            continue;
        }
        if let Some(g) = guard {
            if !eval_expr(ctx, &scope, *g)?.truthy() {
                continue;
            }
        }
        return run_block(ctx, &scope, body);
    }
    Err(EvalError::new(
        juv_rt::terr!("non-exhaustive match: {v}", "match non exhaustif : {v}"),
        line,
    ))
}

/// Tente de faire correspondre `v` au pattern `pat`. Les captures
/// are bound in `scope`. `false` if no match.
pub(crate) fn match_pattern(
    ctx: &Ctx,
    scope: &Env,
    pat: NodeId,
    v: &Value,
    line: u32,
) -> Result<bool, EvalError> {
    match ctx.g.kind(pat) {
        // `_` wildcard; `x` capture (any ident binds the value)
        NodeKind::Ident(name) => {
            if name != "_" {
                scope.set(name, v.clone());
            }
            Ok(true)
        }
        // exact `[p, q]` or `[p, *rest, q]` — a `Spread` in the
        // list pattern captures the middle slice (Python `*x`).
        NodeKind::List(pats) => {
            let Value::List(items) = v else {
                return Ok(false);
            };
            let items = items.lock().unwrap().clone();
            let star = pats
                .iter()
                .position(|p| matches!(ctx.g.kind(*p), NodeKind::Spread(_)));
            match star {
                None => {
                    if items.len() != pats.len() {
                        return Ok(false);
                    }
                    for (p, item) in pats.iter().zip(items) {
                        if !match_pattern(ctx, scope, *p, &item, line)? {
                            return Ok(false);
                        }
                    }
                }
                Some(st) => {
                    let tail = pats.len() - st - 1;
                    if items.len() < st + tail {
                        return Ok(false);
                    }
                    for (p, item) in pats[..st].iter().zip(&items[..st]) {
                        if !match_pattern(ctx, scope, *p, item, line)? {
                            return Ok(false);
                        }
                    }
                    for (p, item) in pats[st + 1..]
                        .iter()
                        .zip(&items[items.len() - tail..])
                    {
                        if !match_pattern(ctx, scope, *p, item, line)? {
                            return Ok(false);
                        }
                    }
                    let NodeKind::Spread(sp) = ctx.g.kind(pats[st]) else {
                        unreachable!()
                    };
                    let mid = items[st..items.len() - tail].to_vec();
                    if !match_pattern(ctx, scope, *sp, &Value::list(mid), line)? {
                        return Ok(false);
                    }
                }
            }
            Ok(true)
        }
        // `{k: p, ..}` — exact dict on present keys: each
        // evaluated key must exist in the subject dict and its value
        // match the sub-pattern (X1 MatchMapping).
        NodeKind::Dict(pairs) => {
            let Value::Dict(m) = v else {
                return Ok(false);
            };
            let m = m.lock().unwrap().clone();
            for (k, pv) in pairs {
                let kv = eval_expr(ctx, scope, *k)?;
                let rk = juv_rt::RtKey::of(&kv)
                    .map_err(|e| EvalError::new(format!("{e}"), line))?;
                let Some(item) = m.get(&rk) else {
                    return Ok(false);
                };
                if !match_pattern(ctx, scope, *pv, item, line)? {
                    return Ok(false);
                }
            }
            Ok(true)
        }
        // Literal / any expr: equality with the evaluated value
        _ => Ok(eval_expr(ctx, scope, pat)? == *v),
    }
}

