//! `Call` arm of the VM loop (`vm.rs`) — target
//! resolution (`Func`/`Closure(BoundFn)` → compiled fn + its home,
//! `vmtc.rs::tgt`/`tcall` pour le tail call) then frame chaining
//! on the shared stack (zero alloc).

use crate::env::Env;
use crate::error::EvalError;
use crate::eval_expr::Ctx;
use crate::eval_stmt::call_fn;
use crate::value::Value;
use crate::vm::{compiled, err, Compiled, Fr};
use crate::vmtc::tgt;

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
        // `len(o)`/`int(o)`/… sur Object → dunders (`builtin`).
        // `slf` = slot 0 de la frame courante (arg `self` des
        // méthodes compilées — `super()` le consulte).
        let slf = fr.v.get(fr.base).cloned();
        if let Some(v) =
            crate::dunder2::builtin(ctx, env, nm, &fr.v[fpos + 1..], line, slf)?
        {
            fr.v.truncate(fpos);
            fr.push(v);
            return Ok(Ck::Done);
        }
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
