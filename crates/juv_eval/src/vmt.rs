//! `Call`/`TCall` arms of the VM loop (`vm.rs`) — target
//! resolution (`Func`/`Closure(BoundFn)` → compiled fn + its home)
//! then frame chaining on the shared stack (zero alloc) or
//! in-place reuse for the tail call (real TCO).

use crate::closures::ClosureBody;
use crate::env::Env;
use crate::error::EvalError;
use crate::eval_expr::Ctx;
use crate::eval_stmt::call_fn;
use crate::value::Value;
use crate::vm::{compiled, err, Compiled, Fr};

/// `Func(i)`/`Closure(BoundFn i)` → (index fn, env capturé
/// `cap` = the closure's DEFINITION env — may
/// différer de `Compiled.home` (def imbriqué appelé ailleurs).
fn tgt(ctx: &Ctx, v: &[Value], fpos: usize) -> Option<(u32, Option<Env>)> {
    match v.get(fpos) {
        Some(&Value::Func(i)) => Some((i, None)),
        Some(&Value::Closure(ci)) => match ctx.rt.closure_body(ci) {
            Some((ClosureBody::BoundFn(j), cap)) => Some((j, Some(cap))),
            _ => None,
        },
        _ => None,
    }
}

/// Issue de `Call` : `Push` = cible compilée — l'appelant empile
/// the current frame's state and jumps (flatten call: one
/// dispatch loop, no Rust recursion per call); `Done` =
/// the call was resolved here (fast builtin or `call_fn`).
pub(super) enum Ck {
    Push(&'static Compiled, Env, usize),
    Done,
}

/// `Call(n)` — hot path: compiled target → `Ck::Push` (args
/// are already contiguous — the callee frame starts above the
/// target `fpos+1`, popped on return by `truncate(fpos)`); else
/// `call_fn` (full interpreter machinery).
pub(super) fn call(
    ctx: &Ctx,
    env: &Env,
    fr: &mut Fr,
    n: usize,
    line: u32,
) -> Result<Ck, EvalError> {
    let fpos = fr.v.len() - n - 1;
    // Pure builtin: args in place (slice — zero alloc),
    // nom-interceptions sautée (foreign/hof/capable/shm/…).
    if let Some(&Value::Builtin(nm)) = fr.v.get(fpos) {
        if crate::vmg::fast_builtin(nm, n, &fr.v[fpos + 1..]) {
            let x = juv_rt::call_builtin(nm, &fr.v[fpos + 1..])
                .map_err(|m| err(m, line))?;
            fr.v.truncate(fpos);
            fr.push(x);
            return Ok(Ck::Done);
        }
    }
    if let Some((i, cap)) = tgt(ctx, fr.v, fpos) {
        // `env` is only a compile hint (`home_of` resolved inside,
        // cached by index). `c2.home` = definition env. Target
        // in the crystal map → full path (deopt to honor).
        let no_crys = !crate::traces::crystal_on()
            || !crate::traces::crystal_known(&ctx.fns[i as usize].name);
        if no_crys {
            // Auto-crystal: sig observée → LEARNED + preuve.
            crate::cgen_hot::learn_call(
                &ctx.fns[i as usize].name,
                &fr.v[fpos + 1..fpos + 1 + n],
            );
        }
        // BoundFn stays interpreted — `compiled` caches per fn
        // index: `Store` slots must not cross captured envs.
        if no_crys && cap.is_none() {
            if let Some(c2) = compiled(ctx, i, env)
                .filter(|c2| n <= c2.nslots as usize)
            {
                let b2 = fpos + 1;
                fr.v.resize(b2 + c2.nslots as usize, Value::None);
                // Callee's register window zeroed (tags of a
                // dead frame at those addresses are poison).
                let e2 = b2 + c2.nslots as usize;
                if fr.regs.len() < e2 {
                    fr.regs.resize(e2, crate::vmty::TSlot::Z);
                }
                fr.regs[b2..e2].fill(crate::vmty::TSlot::Z);
                let fe = cap.unwrap_or_else(|| c2.home.clone());
                return Ok(Ck::Push(c2, fe, fpos));
            }
        }
    }
    let argv = fr.drain(n);
    let f = fr.pop();
    fr.push(call_fn(ctx, env, f, argv, line)?);
    Ok(Ck::Done)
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
