//! Function calls: positional/named args, spread/kwarg unpacking.

use super::*;

pub(crate) fn eval_call(
    ctx: &Ctx,
    env: &Env,
    func: NodeId,
    args: &[NodeId],
    line: u32,
) -> Result<Value, EvalError> {
    // `(x := v)` ingested → `__walrus("x", v)`: binds `x` in the
    // current scope and returns `v`. Correct laziness: `x` only
    // takes the value if the expression is actually evaluated.
    if let NodeKind::Ident(n) = ctx.g.kind(func) {
        if n == "__walrus" && args.len() == 2 {
            let NodeKind::Str(name) = ctx.g.kind(args[0]) else {
                return Err(err(&juv_rt::terr!("__walrus: name expected", "__walrus : nom attendu"), line));
            };
            let v = eval_expr(ctx, env, args[1])?;
            env.set(&name.clone(), v.clone());
            return Ok(v);
        }
    }
    let f = eval_expr(ctx, env, func)?;
    let (pos, named) = eval_args(ctx, env, args)?;
    crate::eval_stmt::call_fn_named(ctx, env, f, pos, named, line)
}

/// Evaluates a call's args → (positional, named).
/// `*l` splats an iterable; `x = e` becomes a named argument.
pub(crate) fn eval_args(
    ctx: &Ctx,
    env: &Env,
    args: &[NodeId],
) -> Result<(Vec<Value>, Vec<(String, Value)>), EvalError> {
    let mut pos = Vec::with_capacity(args.len());
    let mut named = Vec::new();
    for a in args {
        match ctx.g.kind(*a) {
            NodeKind::Spread(e) => {
                let v = eval_expr(ctx, env, *e)?;
                for item in
                    crate::dunder::iterate(ctx, env, &v, ctx.g.get(*e).line, false)?
                {
                    pos.push(item);
                }
            }
            NodeKind::Kwarg { name, value } => {
                named.push((name.clone(), eval_expr(ctx, env, *value)?));
            }
            // `**d` — éclate un dict en arguments nommés
            NodeKind::KwSpread(e) => {
                let v = eval_expr(ctx, env, *e)?;
                let Value::Dict(d) = v else {
                    return Err(EvalError::new(
                        juv_rt::terr!("** expects a dict, got {}", "** attend un dict, reçu {}", v.type_name()),
                        ctx.g.get(*e).line,
                    ));
                };
                for (k, item) in d.lock().unwrap().iter() {
                    let juv_rt::RtKey::Str(s) = k else {
                        return Err(EvalError::new(
                            juv_rt::terr!("**: non-string dict keys", "** : clés du dict non-string"),
                            ctx.g.get(*e).line,
                        ));
                    };
                    named.push((s.clone(), item.clone()));
                }
            }
            _ => pos.push(eval_expr(ctx, env, *a)?),
        }
    }
    Ok((pos, named))
}
