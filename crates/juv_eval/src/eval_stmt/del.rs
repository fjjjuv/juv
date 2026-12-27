//! `del x` / `del t[i]` — unbinding + container slot removal.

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
                juv_rt::call_builtin("del", &[o, i])
                    .map_err(|e| EvalError::new(e, line))?;
            }
            _ => unreachable!("del targets are names or indexes"),
        }
    }
    Ok(Flow::Normal(Value::None))
}
