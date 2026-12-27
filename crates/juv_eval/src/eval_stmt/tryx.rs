//! try/except/finally — error sentinel threading.

use super::*;

/// `try:` — catches an EvalError, tries `except` clauses in
/// order, runs the first matching handler. `finally:` runs
/// ALWAYS (and its flow wins, as in Python).
pub(crate) fn run_try(
    ctx: &Ctx,
    env: &Env,
    body: &[NodeId],
    excepts: &[NodeId],
    finally_: &[NodeId],
    line: u32,
) -> Result<Flow, EvalError> {
    // `expr?` is not an exception — the sentinel crosses except
    // but `finally` still runs before propagating.
    let mut sent: Option<EvalError> = None;
    // Any error (propagation, unmatched, or raised by a handler)
    // is kept in `sent`: `finally` runs BEFORE rethrowing.
    let mut flow = match run_block(ctx, env, body) {
        Ok(f) => f,
        Err(e) if e.propagate => {
            sent = Some(e);
            Flow::Normal(Value::None)
        }
        Err(e) if !excepts.is_empty() => {
            match try_except(ctx, env, &e, excepts, line) {
                Ok(Some(f)) => f,
                Ok(None) => {
                    sent = Some(e); // aucune clause ne matche
                    Flow::Normal(Value::None)
                }
                Err(he) => {
                    sent = Some(he); // the handler itself raised
                    Flow::Normal(Value::None)
                }
            }
        }
        Err(e) => {
            sent = Some(e); // try/finally without except
            Flow::Normal(Value::None)
        }
    };
    if !finally_.is_empty() {
        let f = run_block(ctx, env, finally_)?;
        if !matches!(f, Flow::Normal(Value::None)) {
            flow = f;
            sent = None; // the finally produced a replacing flow
        }
    }
    match sent {
        Some(e) => Err(e),
        None => Ok(flow),
    }
}

/// Tries `except` clauses in order; returns the Flow of the
/// first matching handler (`None` = error propagates).
/// `except T [as e]:` matches if the raised value is an object
/// `isinstance` de T. `except e:` (ident non-classe) = binding
/// catch-all — M1 compat, e gets the raised value or message.
pub(crate) fn try_except(
    ctx: &Ctx,
    env: &Env,
    e: &EvalError,
    excepts: &[NodeId],
    line: u32,
) -> Result<Option<Flow>, EvalError> {
    for &x in excepts {
        let NodeKind::Xcp { ty, name, body } = ctx.g.kind(x) else {
            continue;
        };
        // (matche ?, binding implicite éventuel)
        let (hit, bind) = match ty {
            None => (true, None),
            Some(t) => {
                if let NodeKind::Ident(n) = ctx.g.kind(*t) {
                    // Ident seul : classe → filtre ; autre/irresoluble
                    // → binding catch-all (compat `except e:`).
                    let resolved = env
                        .get(n)
                        .or_else(|| ctx.resolve.get(n).cloned());
                    match resolved {
                        Some(Value::Class(c)) => (
                            matches!(
                                e.payload.as_ref(),
                                Some(Value::Object(o))
                                    if ctx.rt.is_instance(*o, c)
                            ),
                            name.clone(),
                        ),
                        // `except X as e:` — X non résoluble → binding
                        // catch-all sur `e` (le `as` prime sur le nom).
                        _ => (true, name.clone().or_else(|| Some(n.clone()))),
                    }
                } else {
                    match eval_expr(ctx, env, *t)? {
                        Value::Class(c) => (
                            matches!(
                                e.payload.as_ref(),
                                Some(Value::Object(o))
                                    if ctx.rt.is_instance(*o, c)
                            ),
                            name.clone(),
                        ),
                        _ => {
                            return Err(EvalError::new(
                                juv_rt::terr!("except expects a class (or variable name)", "except attend une classe (ou un nom de variable)"),
                                line,
                            ))
                        }
                    }
                }
            }
        };
        if !hit {
            continue;
        }
        if let Some(n) = bind {
            env.set(&n, e.payload.clone().unwrap_or(Value::Str(e.msg.clone())));
        }
        return Ok(Some(run_block(ctx, &env.child(), body)?));
    }
    Ok(None)
}

/// `raise e` — raises an error (value → message; objects get
/// their dunder `str` display for a nicer message).
pub(crate) fn run_raise(
    ctx: &Ctx,
    env: &Env,
    e: NodeId,
    line: u32,
) -> Result<Flow, EvalError> {
    let v = eval_expr(ctx, env, e)?;
    let mut err = EvalError::raised(v.clone(), line);
    if matches!(v, Value::Object(_)) {
        err.msg = display_value(ctx, env, &v, line)
            .unwrap_or_else(|_| format!("{v}"));
    }
    Err(err)
}
