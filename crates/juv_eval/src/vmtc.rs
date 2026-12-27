//! `TCall` — tail call : frame RÉUTILISÉE (vraie TCO, les args
//! bougent en place dans les slots de la frame courante) —
//! + `tgt` : résolution de cible `Func`/`Closure(BoundFn)`.

use crate::closures::ClosureBody;
use crate::env::Env;
use crate::error::EvalError;
use crate::eval_expr::Ctx;
use crate::eval_stmt::call_fn;
use crate::value::Value;
use crate::vm::{compiled, Compiled, Fr};

/// `Func(i)`/`Closure(BoundFn i)` → (index fn, env capturé
/// `cap` = the closure's DEFINITION env — may
/// différer de `Compiled.home` (def imbriqué appelé ailleurs).
pub(super) fn tgt(ctx: &Ctx, v: &[Value], fpos: usize) -> Option<(u32, Option<Env>)> {
    match v.get(fpos) {
        Some(&Value::Func(i)) => Some((i, None)),
        Some(&Value::Closure(ci)) => match ctx.rt.closure_body(ci) {
            Some((ClosureBody::BoundFn(j), cap)) => Some((j, Some(cap))),
            _ => None,
        },
        _ => None,
    }
}

/// `TCall` outcome: `Tail` = frame was reused (code + env
/// to substitute), `Ret` = slow path — `v` is the current
/// fn's return value.
pub(super) enum Tc {
    Tail(&'static Compiled, Env),
    Ret(Value),
}

/// `TCall(n)` — tail call: the frame is REUSED (args → new
/// locals; `cur`/`cenv` swapped by the caller after the match —
/// the scrutinee borrows `cur`).
pub(super) fn tcall(
    ctx: &Ctx,
    env: &Env,
    fr: &mut Fr,
    n: usize,
    base: usize,
    line: u32,
) -> Result<Tc, EvalError> {
    let fpos = fr.v.len() - n - 1;
    if let Some((i, cap)) = tgt(ctx, fr.v, fpos) {
        // Target in the crystal map → `call_fn` (deopt to honor).
        let no_crys = !crate::traces::crystal_on()
            || !crate::traces::crystal_known(&ctx.fns[i as usize].name);
        let c2 = if no_crys && cap.is_none() {
            crate::cgen_hot::learn_call(&ctx.fns[i as usize].name, &fr.v[fpos + 1..fpos + 1 + n]);
            compiled(ctx, i, env).filter(|c2| n <= c2.nslots as usize)
        } else {
            None
        };
        if let Some(c2) = c2 {
            let fenv = cap.unwrap_or_else(|| c2.home.clone());
            // Zero-copy: args are moved in place into
            // the reused frame's slots (zero alloc).
            for k in 0..n {
                fr.v[base + k] =
                    std::mem::replace(&mut fr.v[fpos + 1 + k], Value::None);
            }
            fr.v.truncate(base + n);
            fr.v.resize(base + c2.nslots as usize, Value::None);
            fr.top = base + c2.nslots as usize;
            // Reused frame: the window's registers reset.
            fr.regs.truncate(base);
            fr.regs.resize(fr.top, crate::vmty::TSlot::Z);
            fr.iters.clear();
            return Ok(Tc::Tail(c2, fenv)); // frame réutilisée
        }
    }
    let argv = fr.drain(n);
    let f = fr.pop();
    call_fn(ctx, env, f, argv, line).map(Tc::Ret)
}
