//! `del x` / `del t[i]` — unbinding + container slot removal.
//! `nonlocal a, b` — validation marker (assign writes through).

use super::*;

/// `del` targets: `Ident` removes the binding (owning frame,
/// like `assign`); `Index` delegates to the `del` builtin
/// (dict key / list index).
pub(crate) fn run_del(
    ctx: &Ctx,
    env: &Env,
    targets: &[NodeId],
    line: u32,
) -> Result<Flow, EvalError> {
    for &t in targets {
        match ctx.g.kind(t) {
            NodeKind::Ident(n) => {
                if !env.unset(n) {
                    return Err(EvalError::new(
                        juv_rt::terr!("del: unknown name '{n}'", "del : nom inconnu '{n}'"),
                        line,
                    ));
                }
            }
            NodeKind::Index { obj, index } => {
                let o = eval_expr(ctx, env, *obj)?;
                let i = eval_expr(ctx, env, *index)?;
                if crate::dunder::delitem(ctx, env, &o, i.clone(), line)?.is_none() {
                    juv_rt::call_builtin("del", &[o, i])
                        .map_err(|e| EvalError::new(e, line))?;
                }
            }
            _ => unreachable!("del targets are names or indexes"),
        }
    }
    Ok(Flow::Normal(Value::None))
}

/// `nonlocal a, b` — each name must be bound in an enclosing fn
/// scope already (non-root ancestor). Juv's `assign` writes to
/// the nearest owning frame by default, so the marker is pure
/// validation (Python-compatible errors).
pub(crate) fn run_nonlocal(
    env: &Env,
    names: &[String],
    line: u32,
) -> Result<Flow, EvalError> {
    for n in names {
        if !env.declare_nonlocal(n) {
            return Err(EvalError::new(
                juv_rt::terr!("nonlocal: no binding for '{n}'", "nonlocal : aucune liaison englobante pour '{n}'"),
                line,
            ));
        }
    }
    Ok(Flow::Normal(Value::None))
}
