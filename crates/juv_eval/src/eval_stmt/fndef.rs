//! `def` statement — binds the fn in the current env
//! (root → frozen `Func`, nested → bound `Closure`) + decorators.

use super::*;

pub(crate) fn run_fndef(
    ctx: &Ctx,
    env: &Env,
    id: NodeId,
    name: &str,
    decorators: &[NodeId],
    line: u32,
) -> Result<Flow, EvalError> {
    // Under the root env, `def` captures nothing: direct
    // `Func` (frozen home — calls skip `closure_body`).
    // Sous un env fils, fermeture liée : l'env de définition
    // becomes the lexical home (nested defs see the
    // parent's params — `def w` in `trace` captures `f`).
    let v = fn_index_of(ctx, id)
        .map(|i| {
            if env.is_root() {
                ctx.rt.set_home(i, env);
                Value::Func(i)
            } else {
                Value::Closure(ctx.rt.closure_register(
                    crate::closures::ClosureDef {
                        params: Vec::new(),
                        body: crate::closures::ClosureBody::BoundFn(i),
                        env: env.clone(),
                    },
                ))
            }
        })
        .unwrap_or(Value::None);
    let v = apply_decorators(ctx, env, v, decorators, line)?;
    env.set(name, v);
    Ok(Flow::Normal(Value::None))
}
