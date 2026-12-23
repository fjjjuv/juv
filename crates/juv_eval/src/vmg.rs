//! `LoadG` inline cache (`vm.rs` arm) — global→`Func`/`Closure`
//! resolutions are memoized by name in `Compiled.ic_*`,
//! validated by `VGEN` (bumped on each write)
//! et armées seulement quand `cenv` EST `Compiled.home`.

use crate::env::{vgen, Env};
use crate::error::EvalError;
use crate::eval_expr::Ctx;
use crate::value::Value;
use crate::vm::{err, Compiled, Fr, Instr};
use juv_gsp::NodeId;
use std::collections::HashMap;
use std::sync::atomic::Ordering;

/// Compile un corps de MODULE (top-level, vars = globales).
/// Stmt granularity: outside subset → `Interp(node)` (one
/// `import`/`class`/`try` doesn't throw the whole module back
/// l'interpréteur). `None` seulement si `names` déborde u16.
pub(crate) fn compile_module(
    ctx: &Ctx,
    home: &Env,
    body: &[NodeId],
) -> Option<Compiled> {
    let mut c = crate::vmc::C {
        ops: Vec::new(),
        locs: Vec::new(),
        cur: juv_gsp::Loc::default(),
        slots: HashMap::new(),
        names: Vec::new(),
        loops: Vec::new(),
        is_top: true,
        used: 0,
    };
    for &s in body {
        let (o, n) = (c.ops.len(), c.names.len());
        if c.stmt(ctx.g, s, home, false).is_none() {
            c.ops.truncate(o);
            c.locs.truncate(o); // parallel table — same length
            c.names.truncate(n);
            c.slots.clear(); // top : slots = scratch seuls
            // Fallback interp: the op's loc IS the stmt's span.
            c.cur = ctx.g.get(s).span;
            c.emit(Instr::Interp(s));
        }
        if c.names.len() >= u16::MAX as usize {
            return None;
        }
    }
    c.emit(Instr::Push(Value::None));
    c.emit(Instr::Ret);
    crate::vmc::C::peephole(&mut c.ops);
    let n_names = c.names.len();
    Some(Compiled {
        ops: c.ops,
        locs: c.locs,
        nslots: c.used,
        names: c.names,
        home: home.clone(),
        ic_gen: (0..n_names).map(|_| std::sync::atomic::AtomicU64::new(0)).collect(),
        ic_val: (0..n_names).map(|_| std::sync::atomic::AtomicU64::new(0)).collect(),
    })
}

/// `StoreG(n)` — module var → `env.set` (VGEN bump = ic invalid).
pub(super) fn storeg(cenv: &Env, c: &Compiled, n: u16, fr: &mut Fr) {
    let x = fr.pop();
    cenv.set(&c.names[n as usize], x);
}

/// `Walrus(n)` — `__walrus("x", v)` (X1) : lie `names[n]` et
/// LAISSE `v` au sommet.
pub(super) fn walrus(cenv: &Env, c: &Compiled, n: u16, fr: &mut Fr) {
    cenv.set(&c.names[n as usize], fr.peek());
}

/// `Interp(id)` — module stmt outside subset: interpreter
/// (import/class/try/match…) ; flow de surface interdit.
pub(super) fn interp(
    ctx: &Ctx,
    env: &Env,
    id: NodeId,
    line: u32,
) -> Result<(), EvalError> {
    use crate::error::Flow as F;
    match crate::eval_stmt::run_stmt(ctx, env, id) {
        Ok(F::Normal(_)) => Ok(()),
        Ok(F::Return(_)) | Ok(F::TailCall(_)) => {
            Err(err(&juv_rt::terr!("return outside function", "return hors fonction"), line))
        }
        Ok(_) => Err(err(&juv_rt::terr!("break/continue outside loop", "break/continue hors boucle"), line)),
        Err(e) => Err(e),
    }
}

/// `Builtin` pur → dispatch `juv_rt` direct ? Les noms interceptés
/// by `call_fn` (HOF/caps/shm/wasm…) and `any_ext` keep the
/// chemin complet.
pub(crate) fn fast_builtin(nm: &str, n: usize, args: &[Value]) -> bool {
    if crate::foreign::any_ext() {
        return false;
    }
    match nm {
        "capable" | "shm_init" | "shm_put" | "shm_get" | "shm_getlist"
        | "shm_close" | "shm_refs" | "shm_free"
        | "shm_put_t" | "shm_get_t" | "shm_sweep"
        | "shm_tptr" | "shm_tinfo"
        | "wasm_read" | "wasm_write" | "wasm_setg" | "wasm_imp"
        | "refondre" | "getattr" | "setattr" | "hasattr" | "isinstance"
        | "jget" | "jdel" | "jset" | "jadd" | "jtypeof"
        | "type" | "map" | "filter" | "reduce"
        | "pmap" | "pfilter" | "retry" | "timeout" | "memoize" => false,
        "sorted" => n != 2, // `sorted(l, key)` with 2 args = HOF
        "str" | "print" => {
            // dunder when an arg is an Object
            !args.iter().any(|a| matches!(a, Value::Object(_)))
        }
        _ => true,
    }
}

/// `LoadG(n)`: hot cache (2 atomic loads + ptr_eq) when the
/// global is a fn — else chained lookup then arming.
pub(super) fn loadg(
    ctx: &Ctx,
    cenv: &Env,
    c: &Compiled,
    i: usize,
    fr: &mut Fr,
    line: u32,
) -> Result<(), EvalError> {
    let g = c.ic_gen[i].load(Ordering::Acquire);
    if g != 0 && g == vgen() && cenv.same_env(&c.home) {
        let p = c.ic_val[i].load(Ordering::Relaxed);
        let v = match p >> 32 {
            1 => Value::Func(p as u32),
            _ => Value::Closure(p as u32),
        };
        fr.push(v);
        return Ok(());
    }
    let nm = &c.names[i];
    let g0 = vgen();
    let x = cenv.get(nm).or_else(|| ctx.resolve.get(nm).cloned())
        .ok_or_else(|| {
            // D1 — "did you mean" sur tout l'espace visible.
            let mut cands = cenv.names();
            cands.extend(ctx.resolve.keys().cloned());
            let e = err(&juv_rt::terr!("unknown name '{nm}'", "nom inconnu '{nm}'"), line);
            match crate::suggest::closest(nm, cands.iter().map(String::as_str)) {
                Some(c) => e.with_hint(crate::suggest::did_you_mean(&c)),
                None => e,
            }
        })?;
    // Arms the cache under `home` only; `g0` re-read BEFORE the
    // lookup → a concurrent write invalidates outright.
    if cenv.same_env(&c.home) {
        let p = match &x {
            Value::Func(i) => 1u64 << 32 | *i as u64,
            Value::Closure(ci) => 2u64 << 32 | *ci as u64,
            _ => 0,
        };
        if p != 0 {
            c.ic_val[i].store(p, Ordering::Relaxed);
            c.ic_gen[i].store(g0, Ordering::Release);
        }
    }
    fr.push(x);
    Ok(())
}
