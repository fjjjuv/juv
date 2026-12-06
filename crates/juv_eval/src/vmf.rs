//! Infra runtime de la VM : frame `Fr`, pile partagée `STK`,
//! cache `compiled`, point d'entrée `call_vm`. La boucle vit dans
//! `vm.rs`, les appels dans `vmt.rs`.

use crate::env::Env;
use crate::error::EvalError;
use crate::eval_expr::Ctx;
use crate::value::Value;
use crate::vm::{run_at, Compiled, Instr};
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

impl crate::vmc::C {
    pub fn emit(&mut self, i: Instr) -> u32 {
        self.ops.push(i);
        (self.ops.len() - 1) as u32
    }
    /// Écrit la cible d'un saut émis (Jmp/JmpIf*/Next).
    pub fn patch(&mut self, at: u32, to: u32) {
        match &mut self.ops[at as usize] {
            Instr::Jmp(t) | Instr::JmpIfF(t) | Instr::Next(_, t) => *t = to,
            _ => unreachable!(),
        }
    }
    pub fn pos(&self) -> u32 {
        self.ops.len() as u32
    }
    /// Stmt à `Flow::Normal(None)` en dernière position de la fn
    /// (Assign, boucles, index/attr/unpack/assert…) → rend none.
    pub fn endv(&mut self, last: bool) {
        if last {
            self.emit(Instr::Push(Value::None));
            self.emit(Instr::Ret);
        }
    }
    /// Slot d'assignation : local nouveau si le nom n'existe pas
    /// dans `home` (sinon = écriture globale → fn non compilable).
    pub fn slot(&mut self, n: &str, home: &Env) -> Option<u16> {
        if let Some(s) = self.slots.get(n) {
            return Some(*s);
        }
        if home.get(n).is_some() {
            return None;
        }
        let s = self.slots.len() as u16;
        self.slots.insert(n.to_string(), s);
        Some(s)
    }
    /// Index stable d'un nom de global (table `names` du code).
    pub fn glob(&mut self, n: &str) -> u16 {
        if let Some(i) = self.names.iter().position(|m| m == n) {
            return i as u16;
        }
        self.names.push(n.to_string());
        (self.names.len() - 1) as u16
    }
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
