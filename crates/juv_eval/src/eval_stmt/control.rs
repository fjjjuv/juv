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
        // `Cls()` — class pattern: matches iff v is an instance
        // (subclasses included, like Python isinstance). Args
        // `Cls(x, y)` = attribute sub-patterns — not supported.
        NodeKind::Call { func, args } => {
            if !args.is_empty() {
                return Err(EvalError::new(
                    juv_rt::terr!(
                        "class sub-patterns not supported — use `case x if isinstance(x, Cls)`",
                        "sous-patterns de classe non supportés — utilise `case x if isinstance(x, Cls)`"
                    ),
                    line,
                ));
            }
            let f = eval_expr(ctx, scope, *func)?;
            let Value::Class(c) = f else {
                return Err(EvalError::new(
                    juv_rt::terr!(
                        "call pattern needs a class — write `case Cls():`",
                        "pattern d'appel : une classe est attendue — `case Cls():`"
                    ),
                    line,
                ));
            };
            match v {
                Value::Object(o) => Ok(ctx.rt.is_instance(*o, c)),
                _ => Ok(false),
            }
        }
        _ => super::pat::match_composite(ctx, scope, pat, v, line),
    }
}
