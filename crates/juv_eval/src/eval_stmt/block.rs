//! Block runner + decorator application.

use super::*;

/// Executes a suite of statements.
pub(crate) fn run_block(
    ctx: &Ctx,
    env: &Env,
    stmts: &[NodeId],
) -> Result<Flow, EvalError> {
    let mut last = Value::None;
    for &s in stmts {
        match run_stmt(ctx, env, s)? {
            Flow::Normal(v) => last = v,
            f => return Ok(f),
        }
    }
    Ok(Flow::Normal(last))
}

/// Applies `@d1 @d2` to a value — the decorator closest to
/// the declaration is applied first (`f = d1(d2(f))`).
pub(crate) fn apply_decorators(
    ctx: &Ctx,
    env: &Env,
    mut v: Value,
    decs: &[NodeId],
    line: u32,
) -> Result<Value, EvalError> {
    for d in decs.iter().rev() {
        // `@static` = marqueur compile-time (cristallisation
        // explicit) — not a runtime transformation.
        if matches!(ctx.g.kind(*d), NodeKind::Ident(n) if n == "static") {
            continue;
        }
        let f = eval_expr(ctx, env, *d)?;
        v = call_fn(ctx, env, f, vec![v], line)?;
    }
    Ok(v)
}
