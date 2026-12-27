//! Trampoline call machinery + Step enum.

use super::*;

/// Core of a user-fn call: traces, arity, binding
/// positionnels/nommés/défauts/*rest, exécution du corps.
/// `home`: forced captured env (BoundFn — nested `def`); else
/// `home_of` (module fn) then calling env.
pub(crate) fn call_func(
    ctx: &Ctx,
    env: &Env,
    i: u32,
    args: Vec<Value>,
    named: Vec<(String, Value)>,
    line: u32,
    home: Option<Env>,
    skey: u64,
) -> Result<Value, EvalError> {
    let fd = &ctx.fns[i as usize];
    // E2: fast path — compilable fn + positional call + no
    // native impl → the VM runs it without paying the preamble (sig,
    // contracts, scope). `compile` refuses fns with contracts/state/
    // generators → they keep the full path below.
    // Signatures/proofs counted on demand (ACTIVE/PON).
    // `home.is_none()`: a BoundFn's captured env decides which
    // names are captured (`slot()` checks `home.get`) — the
    // cache keys on the fn index, so a compile under one captured
    // env must not be reused under another → closures stay
    // interpreted (write-through to the owning frame preserved).
    if crate::vm::enabled()
        && named.is_empty()
        && home.is_none()
        && juv_cgen::native_sig(&fd.name).is_none()
        && !crate::traces::crystal_known(&fd.name)
    {
        if let Some(c) = crate::vm::compiled(ctx, i, env)
            .filter(|c| args.len() <= c.nslots as usize)
        {
            // Depth guard too: mixed VM↔interpreter
            // recursion goes through here at each hop.
            let _g = DepthGuard::enter(line)?;
            let fenv = home.as_ref().unwrap_or(&c.home);
            let r = crate::vm::run_compiled(ctx, fenv, c, &args, line);
            if crate::traces::tracing() || crate::traces::proofs_on() {
                let sig =
                    args.iter().map(sig_name).collect::<Vec<_>>().join(",");
                crate::traces::record_call(&fd.name, sig.clone());
                crate::cgen_hot::learn_sig(&fd.name, &sig);
                match &r {
                    Ok(_) => crate::traces::record_proof(&fd.name, &sig),
                    Err(e) if !e.propagate => {
                        crate::traces::record_err(&fd.name, &sig, err_kind(e))
                    }
                    _ => {}
                }
            }
            return r;
        }
    }
    // I-6/M6: at call exit, the observed signature becomes
    // a proof (success) or a causal error edge (failure) —
    // counted in `.gspdb` under `juv trace` only.
    let name = fd.name.clone();
    let sig: String = args
        .iter()
        .map(sig_name)
        .collect::<Vec<_>>()
        .join(",");
    let r = call_func_in(ctx, env, i, args, named, line, home, skey, &sig);
    crate::cgen_hot::learn_sig(&name, &sig);
    match &r {
        Ok(_) => crate::traces::record_proof(&name, &sig),
        Err(e) if !e.propagate => {
            crate::traces::record_err(&name, &sig, err_kind(e))
        }
        _ => {}
    }
    r
}

/// Error kind for causal edges — `e.msg` (the business
/// message, without the "line N:" prefix), first segment capped.
pub(crate) fn err_kind(e: &EvalError) -> String {
    let k = e.msg.split([':', '—', '\n']).next().unwrap_or("err");
    k.chars().take(32).collect::<String>().replace('|', "/")
}

pub(crate) fn call_func_in(
    ctx: &Ctx,
    env: &Env,
    i: u32,
    args: Vec<Value>,
    named: Vec<(String, Value)>,
    line: u32,
    home: Option<Env>,
    skey: u64,
    sig: &str,
) -> Result<Value, EvalError> {
    // Garde anti stack-overflow : profondeur d'appels bornée.
    // Thread-local counter → correct under parallel eval too.
    let _guard = DepthGuard::enter(line)?;
    // Curseur `super()` : la classe DÉFINISSANTE de la méthode
    // (None pour les fns ordinaires) — dépilé par le guard.
    let _sg = crate::dunder3::SuperGuard::enter(ctx.rt.fn_class_of(i));
    // Trampoline TCO mutuelle : `return f(args)` → `TC` → reboucle
    // HERE on the target — constant Rust stack (f↔g included).
    let mut cur = crate::error::TC { i, home, skey, args };
    let mut cur_named = named;
    let mut isig = sig.to_string();
    loop {
        match frame(ctx, env, &cur, &cur_named, line, &isig)? {
            Step::Done(v) => return Ok(v),
            Step::Hop(t) => {
                // TCO : même frame, nouvelle cible → swap du curseur.
                crate::dunder3::swap_super(ctx.rt.fn_class_of(t.i));
                isig =
                    t.args.iter().map(sig_name).collect::<Vec<_>>().join(",");
                cur_named = Vec::new();
                cur = *t;
            }
        }
    }
}

/// One TCO trampoline iteration: runs call `cur` (trace,
/// deopt, native dispatch, contracts, body). `Hop` = the fn
/// ended in a tail call → the target becomes `cur`.
pub(crate) enum Step {
    Done(Value),
    Hop(Box<crate::error::TC>),
}

