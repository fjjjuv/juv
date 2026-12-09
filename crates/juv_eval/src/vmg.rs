//! Inline cache de `LoadG` (bras `vm.rs`) — les résolutions de
//! globales vers `Func`/`Closure` sont mémoïsées par nom dans
//! `Compiled.ic_*`, validées par `VGEN` (bump à chaque écriture)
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
/// Granularité stmt : hors sous-ensemble → `Interp(node)` (un
/// `import`/`class`/`try` ne renvoie pas tout le module à
/// l'interpréteur). `None` seulement si `names` déborde u16.
pub(crate) fn compile_module(
    ctx: &Ctx,
    home: &Env,
    body: &[NodeId],
) -> Option<Compiled> {
    let mut c = crate::vmc::C {
        ops: Vec::new(),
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
            c.names.truncate(n);
            c.slots.clear(); // top : slots = scratch seuls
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
        nslots: c.used,
        names: c.names,
        home: home.clone(),
        ic_gen: (0..n_names).map(|_| std::sync::atomic::AtomicU64::new(0)).collect(),
        ic_val: (0..n_names).map(|_| std::sync::atomic::AtomicU64::new(0)).collect(),
    })
}

/// `StoreG(n)` — var de module → `env.set` (bump VGEN = ic invalide).
pub(super) fn storeg(cenv: &Env, c: &Compiled, n: u16, fr: &mut Fr) {
    let x = fr.pop();
    cenv.set(&c.names[n as usize], x);
}

/// `Walrus(n)` — `__walrus("x", v)` (X1) : lie `names[n]` et
/// LAISSE `v` au sommet.
pub(super) fn walrus(cenv: &Env, c: &Compiled, n: u16, fr: &mut Fr) {
    cenv.set(&c.names[n as usize], fr.peek());
}

/// `Interp(id)` — stmt de module hors sous-ensemble : interpréteur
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
            Err(err("return hors fonction", line))
        }
        Ok(_) => Err(err("break/continue hors boucle", line)),
        Err(e) => Err(e),
    }
}

/// `Builtin` pur → dispatch `juv_rt` direct ? Les noms interceptés
/// par `call_fn` (HOF/caps/shm/wasm…) et `any_ext` gardent le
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
        "sorted" => n != 2, // `sorted(l, key)` à 2 args = HOF
        "str" | "print" => {
            // dunder quand un arg est un Object
            !args.iter().any(|a| matches!(a, Value::Object(_)))
        }
        _ => true,
    }
}

/// `LoadG(n)` : cache chaud (2 loads atomiques + ptr_eq) quand la
/// globale est une fn — sinon lookup chaîné puis armement.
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
        .ok_or_else(|| err(format!("nom inconnu '{nm}'"), line))?;
    // Arme le cache sous `home` seulement ; `g0` relu AVANT le
    // lookup → une écriture concurrente invalide d'office.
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
