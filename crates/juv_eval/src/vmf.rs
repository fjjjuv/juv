//! Infra runtime de la VM : frame `Fr`, pile partagée `STK`,
//! cache `compiled`, point d'entrée `call_vm`. La boucle vit dans
//! `vm.rs`, les appels dans `vmt.rs`.

use crate::env::Env;
use crate::error::EvalError;
use crate::eval_expr::Ctx;
use crate::value::Value;
use crate::vm::{run_at, Compiled};
use std::sync::{Arc, OnceLock, RwLock};

static CACHE: OnceLock<RwLock<Vec<OnceLock<Option<Arc<Compiled>>>>>> =
    OnceLock::new();

std::thread_local! {
    /// Pile opérandes+locales partagée — réentrée gérée par
    /// `mem::replace` (le niveau imbriqué repart d'un Vec neuf).
    static STK: std::cell::RefCell<Vec<Value>> =
        std::cell::RefCell::new(Vec::with_capacity(256));
}

/// Itérateur d'un `for` de la frame : `V` = items matérialisés +
/// curseur ; `R` = `range` PARESSEUX (cur, stop, step) — le `for x
/// in range(n)` ne matérialise jamais la liste (mémoire O(1)).
pub enum IterSt {
    V(Vec<Value>, usize),
    R(i64, i64, i64),
}

/// Vue d'une frame : `v` = pile partagée, `[base, top)` = locals,
/// `[top, len)` = opérandes. `pop` ne descend jamais sous `top`.
/// `iters` = itérateurs des `for` de la frame.
pub struct Fr<'a> {
    pub v: &'a mut Vec<Value>,
    pub base: usize,
    pub top: usize,
    pub iters: &'a mut Vec<IterSt>,
}
impl Fr<'_> {
    #[inline]
    pub fn push(&mut self, x: Value) { self.v.push(x) }
    #[inline]
    pub fn pop(&mut self) -> Value {
        if self.v.len() > self.top { self.v.pop().unwrap() } else { Value::None }
    }
    /// Draine les `n` valeurs du haut (ordre conservé).
    #[inline]
    pub fn drain(&mut self, n: usize) -> Vec<Value> {
        self.v.drain(self.v.len() - n..).collect()
    }
    #[inline]
    pub fn get(&self, s: u16) -> Value { self.v[self.base + s as usize].clone() }
    #[inline]
    pub fn set(&mut self, s: u16, x: Value) { self.v[self.base + s as usize] = x; }
}

/// Fn compilée (cache par index — read-lock + load atomique par
/// appel à chaud).
pub(crate) fn compiled(ctx: &Ctx, i: u32, env: &Env) -> Option<Arc<Compiled>> {
    let t = CACHE.get_or_init(|| {
        RwLock::new(
            (0..ctx.fns.len().max(64)).map(|_| OnceLock::new()).collect(),
        )
    });
    if i as usize >= t.read().unwrap().len() {
        t.write().unwrap().resize_with(i as usize + 64, OnceLock::new);
    }
    t.read().unwrap()[i as usize]
        .get_or_init(|| crate::vmc::compile(ctx, i, env).map(Arc::new))
        .clone()
}

/// `Func i` via la VM : compilée une fois, `None` = hors
/// sous-ensemble → l'appelant garde l'interpréteur.
pub fn call_vm(
    ctx: &Ctx,
    i: u32,
    args: &[Value],
    env: &Env,
    line: u32,
) -> Option<Result<Value, EvalError>> {
    let c = compiled(ctx, i, env)?;
    if std::env::var_os("JUV_VM_DEBUG").is_some() {
        eprintln!("[vm] fn#{i} → {} ops, {} slots", c.ops.len(), c.nslots);
    }
    if args.len() > c.nslots as usize {
        return None;
    }
    Some(STK.with(|s| {
        let mut v = std::mem::replace(&mut *s.borrow_mut(), Vec::with_capacity(64));
        let base = v.len();
        v.extend_from_slice(args);
        v.resize(base + c.nslots as usize, Value::None);
        let r = run_at(ctx, env, &c, base, &mut v, 0, line);
        v.truncate(base);
        let mut cell = s.borrow_mut();
        if v.capacity() > cell.capacity() {
            *cell = v;
        }
        r
    }))
}
