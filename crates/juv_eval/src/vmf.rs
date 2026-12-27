//! VM runtime infra: frame `Fr`, shared stack `STK`,
//! `compiled` cache, `call_vm` entry point. The loop lives in
//! `vm.rs`, calls in `vmt.rs`.

use crate::env::Env;
use crate::error::EvalError;
use crate::eval_expr::Ctx;
use crate::value::Value;
use crate::vm::{run_at, Compiled};
use std::collections::HashMap;
use std::sync::atomic::{AtomicPtr, Ordering};
use std::sync::RwLock;

/// Lock-free cache of compiled fns: `&'static Compiled` (intentional
/// leak — immutable entries, live as long as the process).
/// Fixed table + `HashMap` fallback for out-of-bounds indices.
const CFAST: usize = 4096;
const NPTR: AtomicPtr<Compiled> = AtomicPtr::new(std::ptr::null_mut());
static CFN: [AtomicPtr<Compiled>; CFAST] = [NPTR; CFAST];
static CSLOW: std::sync::LazyLock<RwLock<HashMap<u32, &'static Compiled>>> =
    std::sync::LazyLock::new(|| RwLock::new(HashMap::new()));

std::thread_local! {
    /// Shared operands+locals stack — reentrancy handled by
    /// `mem::replace` (the nested level restarts on a fresh Vec).
    static STK: std::cell::RefCell<Vec<Value>> =
        std::cell::RefCell::new(Vec::with_capacity(256));
    /// Typed registers parallel to `STK` (absolute index) — same
    /// reentrancy protocol as the value stack.
    static REGS: std::cell::RefCell<Vec<crate::vmty::TSlot>> =
        std::cell::RefCell::new(Vec::with_capacity(256));
}

/// Fn compilée — chemin chaud = 1 load atomique, zéro verrou ni
/// clone (`&'static`: entries are never freed).
pub(crate) fn compiled(ctx: &Ctx, i: u32, env: &Env) -> Option<&'static Compiled> {
    if let Some(slot) = CFN.get(i as usize) {
        let p = slot.load(Ordering::Acquire);
        if !p.is_null() {
            // SAFETY: `p` points to a Compiled leaked in `CFN`,
            // immutable and never freed while the process lives.
            return Some(unsafe { &*p });
        }
    } else if let Some(&c) = CSLOW.read().unwrap().get(&i) {
        return Some(c);
    }
    // Deterministic compile: DEFINITION env (`home_of`), not
    // the caller's — the result keeps `home`.
    let cenv = ctx.rt.home_of(i).unwrap_or_else(|| env.clone());
    let c: &'static Compiled =
        Box::leak(Box::new(crate::vmc::compile(ctx, i, &cenv)?));
    if let Some(slot) = CFN.get(i as usize) {
        // Course perdue → l'autre version gagne (c fuit — rare).
        let _ = slot.compare_exchange(
            std::ptr::null_mut(),
            c as *const Compiled as *mut Compiled,
            Ordering::AcqRel,
            Ordering::Acquire,
        );
    } else {
        CSLOW.write().unwrap().insert(i, c);
    }
    Some(c)
}

/// `Func i` via the VM: compiled once, `None` = outside the
/// subset → the caller keeps the interpreter.
pub fn call_vm(
    ctx: &Ctx,
    i: u32,
    args: &[Value],
    env: &Env,
    line: u32,
) -> Option<Result<Value, EvalError>> {
    let c = compiled(ctx, i, env)?;
    if args.len() > c.nslots as usize {
        return None;
    }
    Some(run_compiled(ctx, env, &c, args, line))
}

/// Runs an already-compiled fn on the shared stack.
pub(crate) fn run_compiled(
    ctx: &Ctx,
    env: &Env,
    c: &'static Compiled,
    args: &[Value],
    line: u32,
) -> Result<Value, EvalError> {
    STK.with(|s| {
        REGS.with(|g| {
            // `Vec::new()` (not with_capacity): the cell keeps an
            // EMPTY stack during the call — nested calls create
            // theirs; on return the largest stays pooled.
            let mut v = std::mem::replace(&mut *s.borrow_mut(), Vec::new());
            let mut rg = std::mem::replace(&mut *g.borrow_mut(), Vec::new());
            let base = v.len();
            v.extend_from_slice(args);
            v.resize(base + c.nslots as usize, Value::None);
            rg.truncate(base);
            rg.resize(base + c.nslots as usize, crate::vmty::TSlot::Z);
            // `super()` : curseur de la fn compilée + repli à la
            // profondeur d'entrée (Ok ET Err — sinon pile souillée).
            let m = crate::dunder3::mark_super();
            crate::dunder3::push_super(c.fclass);
            let r = run_at(ctx, env, c, base, &mut v, &mut rg, 0, line);
            crate::dunder3::trunc_super(m);
            v.truncate(base);
            rg.truncate(base);
            let mut cell = s.borrow_mut();
            if v.capacity() > cell.capacity() {
                *cell = v;
            }
            let mut gcell = g.borrow_mut();
            if rg.capacity() > gcell.capacity() {
                *gcell = rg;
            }
            r
        })
    })
}
