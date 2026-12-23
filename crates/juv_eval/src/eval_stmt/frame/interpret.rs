//! Contracts + body: `state:` init, `requires:` checks,
//! `run_block` → `ensures:`/generator/TCO tail handling.

use super::*;

#[allow(clippy::too_many_arguments)]
pub(super) fn finish(
    ctx: &Ctx,
    scope: &Env,
    state_init: Option<Env>,
    stas: &[&Vec<NodeId>],
    reqs: &[&Vec<NodeId>],
    enss: &[&Vec<NodeId>],
    normal: &[NodeId],
    fd: &FnDef,
    skey: u64,
    line: u32,
) -> Result<Step, EvalError> {
    // M6 — `state:`: run ONCE, in the persistent env
    // (not the call scope — it couldn't see the params).
    if let Some(senv) = state_init {
        for b in stas {
            for s in b.iter() {
        run_stmt(ctx, &senv, *s)?;
            }
        }
        ctx.rt.mark_state_init(skey);
    }
    // M6 — `requires:`: re-checked on EACH iteration (args
    // du trampoline = contrat appliqué aux nouveaux args).
    for b in reqs {
        for s in b.iter() {
            match run_stmt(ctx, &scope, *s)? {
        Flow::Normal(v) if !v.truthy() => {
            return Err(EvalError::new(
                juv_rt::terr!("'requires' contract violated in '{}'", "contrat 'requires' violé dans '{}'", fd.name),
                line,
            ));
        }
        Flow::Normal(_) => {}
        Flow::TailCall(ta) => return Ok(Step::Hop(ta)),
        Flow::Return(v) => return Ok(Step::Done(v)),
        _ => {
            return Err(EvalError::new(
                juv_rt::terr!("break/continue inside a contract", "break/continue dans un contrat"),
                line,
            ))
        }
            }
        }
    }
    // Eager generator: yields baseline BEFORE the body —
    // internal yields are drained into a return list.
    let base = ctx.rt.yields_len();
    match run_block(ctx, &scope, &normal) {
        // `expr?`: none propagates → the function returns none
        Err(e) if e.propagate => return Ok(Step::Done(Value::None)),
        // M6 cont. — causal edge: the error carries the
        // call chain (`boom ← g ← f`) — crossed frames
        // are appended at each propagation.
        Err(mut e) => {
            e.msg = format!("{} ← {}", e.msg, fd.name);
            return Err(e);
        }
        Ok(flow) => {
            // TCO: tail call to self → re-loop
            // with the new args (constant frame).
            if let Flow::TailCall(ta) = flow {
        return Ok(Step::Hop(ta));
            }
            if fd.gen {
        let vs = ctx.rt.drain_yields(base);
        return Ok(Step::Done(Value::list(vs)));
            }
            return match flow {
        Flow::Return(v) | Flow::Normal(v) => {
            // M6 — `ensures:`: `result` bound to the
            // returned value, contracts evaluated.
            if !enss.is_empty() {
                scope.set("result", v.clone());
                for b in enss {
            for s in b.iter() {
                match run_stmt(ctx, &scope, *s)? {
                    Flow::Normal(v2) if !v2.truthy() => {
                return Err(EvalError::new(
                    juv_rt::terr!(
                        "'ensures' contract violated in '{}'", "contrat 'ensures' violé dans '{}'",
                        fd.name
                    ),
                    line,
                ));
                    }
                    Flow::Normal(_) => {}
                    _ => {
                return Err(EvalError::new(
                    juv_rt::terr!("break/continue inside a contract", "break/continue dans un contrat"),
                    line,
                ))
                    }
                }
            }
                }
            }
            Ok(Step::Done(v))
        }
        Flow::Break | Flow::Continue | Flow::TailCall(_) => {
            Err(EvalError::new(
                juv_rt::terr!("break/continue outside loop", "break/continue hors boucle"),
                line,
            ))
        }
            };
        }
    }
}
