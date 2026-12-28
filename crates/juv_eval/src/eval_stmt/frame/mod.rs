//! `frame` — one trampoline step for a fn call:
//! crystal-native fast path → M6 contract partition → VM or
//! interpreted (bind args → state/requires → run_block → ensures).

use super::*;

mod bindargs;
mod interpret;
mod native;

pub(crate) fn frame(
    ctx: &Ctx,
    env: &Env,
    cur: &crate::error::TC,
    cur_named: &[(String, Value)],
    line: u32,
    sig: &str,
) -> Result<Step, EvalError> {
    let i = cur.i;
    let fd = &ctx.fns[i as usize];
    let args = &cur.args;
    let home = &cur.home;
    let skey = cur.skey;
    // Trace I-6 : signature observée (cristallisation future) —
    // homogeneous lists carry their element (`list<int>`…).
    // (`sig` computed by the `call_func` envelope — proof/error.)
    crate::traces::record_call(&fd.name, sig.to_string());
    // Mode cristal (C9 douce) : fn monomorphe + signature inconnue
    // → deopt: the call continues interpreted and the trace widens
    // (the fn becomes polymorphic — future re-crystallization).
    if let Some(m) = crate::traces::check_crystal(&fd.name, &sig, line) {
        crate::traces::note_deopt(&fd.name, &sig);
        eprintln!("[deopt] {m}");
    }
    // E2: crystallized fn compiled to C — native call if args
    // match the signature (Int value, Bool 0/1, Float bit-pattern,
    // homogeneous list → pointer to `[len | data]` buffer prepared
    // here — universal int64_t ABI); else interpreted (C9 deopt).
    // E2: crystallized fn compiled to C — native call if args
    // match the signature (Int value, Bool 0/1, Float bit-pattern,
    // homogeneous list → pointer to `[len | data]` buffer prepared
    // here — universal int64_t ABI); else interpreted (C9 deopt).
    if let Some(v) = native::try_native(fd, args, line)? {
        return Ok(Step::Done(v));
    }
    // M6 — body partition: `requires:`/`ensures:`/`state:` are
    // extracted (leading def blocks only); `normal` = body.
    let mut reqs: Vec<&Vec<NodeId>> = Vec::new();
    let mut enss: Vec<&Vec<NodeId>> = Vec::new();
    let mut stas: Vec<&Vec<NodeId>> = Vec::new();
    let mut normal: Vec<NodeId> = Vec::new();
    for s in fd.body.iter() {
        match ctx.g.kind(*s) {
            NodeKind::Requires(b) => reqs.push(b),
            NodeKind::Ensures(b) => enss.push(b),
            NodeKind::State(b) => stas.push(b),
            _ => normal.push(*s),
        }
    }
    let cur_args = &cur.args;
    // E2 cont.: `juv run --vm` + compilable fn + simple call →
    // stack machine; else normal path (interpreter/TCO).
    // Fns arrive as `Closure(BoundFn)` (each `def` binds
    // its home) — no skey filter: the VM compiles by fn index
    // and gets `home` (= captured env) for globals.
    // BoundFn (`home` = captured env): same guard as `call_func` —
    // closures keep the interpreter so `x = v` writes through
    // to the owning captured frame.
    if crate::vm::enabled() && cur_named.is_empty() && stas.is_empty() && home.is_none() {
        if let Some(r) = crate::vm::call_vm(
            ctx,
            i,
            cur_args,
            &home.clone().or_else(|| ctx.rt.home_of(i)).unwrap_or_else(|| env.child()),
            line,
        )
        {
            return r.map(Step::Done);
        }
    }
    let home_env = home.clone().or_else(|| ctx.rt.home_of(i));
        // `state:` → persistent env interposed between scope and home:
        // bindings survive across calls (initialized once).
        let (scope, state_init) = if stas.is_empty() {
            (
                home_env.map(|h| h.child_scope()).unwrap_or_else(|| env.child_scope()),
                None,
            )
        } else {
            let parent = home_env.as_ref().unwrap_or(env);
            let (senv, need) = ctx.rt.state_env(skey, parent);
            (senv.child_scope(), if need { Some(senv) } else { None })
        };
        {
        bindargs::bind(ctx, &scope, fd, cur_args, cur_named, line)?;
        interpret::finish(
            ctx, &scope, state_init, &stas, &reqs, &enss, &normal,
            fd, skey, line,
        )
    }
}
