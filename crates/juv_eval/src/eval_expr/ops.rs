//! Binary/parallel/comparison operators + unary negation.

use super::*;

pub(crate) fn eval_binary(
    ctx: &Ctx,
    env: &Env,
    op: u8,
    lhs: NodeId,
    rhs: NodeId,
    line: u32,
) -> Result<Value, EvalError> {
    let op = BinOp::try_from(op).map_err(|_| err("op binaire ?", line))?;
    match op {
        BinOp::And => {
            let l = eval_expr(ctx, env, lhs)?;
            if !l.truthy() {
                return Ok(Value::Bool(false));
            }
            Ok(Value::Bool(eval_expr(ctx, env, rhs)?.truthy()))
        }
        BinOp::Or => {
            let l = eval_expr(ctx, env, lhs)?;
            if l.truthy() {
                return Ok(Value::Bool(true));
            }
            Ok(Value::Bool(eval_expr(ctx, env, rhs)?.truthy()))
        }
        _ => {
            // Indépendance causale → parallélisme opportuniste, mais
            // only if the work justifies it: both branches
            // must contain a call (avoids the atomic CAS on
            // trivial operations — adjacent in memory, the budget's
            // cache line would be contended by all threads).
            let heavy = matches!(ctx.g.kind(lhs), NodeKind::Call { .. })
                || matches!(ctx.g.kind(rhs), NodeKind::Call { .. });
            if heavy {
                if let Some(slot) = try_take_slot() {
                    return eval_par(ctx, env, op, lhs, rhs, line, slot);
                }
            }
            let l = eval_expr(ctx, env, lhs)?;
            let r = eval_expr(ctx, env, rhs)?;
            crate::dunder::binop_or(ctx, env, op, l, r, line)
        }
    }
}

/// Evaluates lhs on the current thread, rhs on a pool worker (M2) —
/// no more fresh thread per branch: workers sleep on a channel.
pub(crate) fn eval_par(
    ctx: &Ctx,
    env: &Env,
    op: BinOp,
    lhs: NodeId,
    rhs: NodeId,
    line: u32,
    _slot: ParSlot,
) -> Result<Value, EvalError> {
    // Safety: `recv` blocks until the job ends — the
    // captured `ctx`/`env` borrows stay valid throughout.
    // Pool saturated (nested parallel jobs) → rhs evaluated inline,
    // never deadlock by starvation.
    let h = unsafe { crate::pool::submit_scoped(|| eval_expr(ctx, env, rhs)) };
    let Some(h) = h else {
        let l = eval_expr(ctx, env, lhs)?;
        let r = eval_expr(ctx, env, rhs)?;
        return crate::dunder::binop_or(ctx, env, op, l, r, line);
    };
    // An lhs panic would short-circuit the recv → borrows
    // would escape: catch_unwind guarantees the join.
    let l = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        eval_expr(ctx, env, lhs)
    }));
    let r = h.recv().expect("worker du pool mort");
    let l = match l {
        Ok(v) => v,
        Err(p) => std::panic::resume_unwind(p),
    };
    crate::dunder::binop_or(ctx, env, op, l?, r?, line)
}

/// `a < b < c` — each middle operand is evaluated only once
/// (the `rhs` result becomes the next comparison's `lhs`).
/// `a < b < c` — each middle operand is evaluated only once
/// (the `rhs` result becomes the next comparison's `lhs`).
pub(crate) fn eval_cmp_chain(
    ctx: &Ctx,
    env: &Env,
    first: NodeId,
    ops: &[(u8, NodeId)],
    line: u32,
) -> Result<Value, EvalError> {
    let mut lhs = eval_expr(ctx, env, first)?;
    for (op, rhs_id) in ops {
        let op = BinOp::try_from(*op).map_err(|_| err("op binaire ?", line))?;
        let rhs = eval_expr(ctx, env, *rhs_id)?;
        if !crate::dunder::binop_or(ctx, env, op, lhs.clone(), rhs.clone(), line)?.truthy() {
            return Ok(Value::Bool(false));
        }
        lhs = rhs;
    }
    Ok(Value::Bool(true))
}

pub(crate) fn neg(v: Value, line: u32) -> Result<Value, EvalError> {
    match v {
        Value::Int(i) => i
            .checked_neg()
            .map(Value::Int)
            .ok_or_else(|| err(&juv_rt::terr!(
                "i64 overflow (neg) — use `big(n)` for big integers",
                "débordement i64 (neg) — `big(n)` pour les grands entiers"), line)),
        Value::Float(f) => Ok(Value::Float(-f)),
        other => Err(err(&juv_rt::terr!("-{t} not possible", "-{t} impossible", t = other.type_name()), line)),
    }
}

