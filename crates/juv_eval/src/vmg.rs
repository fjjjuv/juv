//! `LoadG` inline cache (`vm.rs` arm) — global→`Func`/`Closure`
//! resolutions are memoized by name in `Compiled.ic_*`,
//! validated by `VGEN` (bumped on each write)
//! et armées seulement quand `cenv` EST `Compiled.home`.

use crate::env::Env;
use crate::error::EvalError;
use crate::eval_expr::Ctx;
use crate::value::Value;
use crate::vm::{err, Compiled, Fr, Instr};
use juv_gsp::NodeId;
use std::collections::HashMap;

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
        fclass: None, // module top-level — pas une méthode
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

mod loadg;

pub(crate) use loadg::fast_builtin;
pub(super) use loadg::loadg;
