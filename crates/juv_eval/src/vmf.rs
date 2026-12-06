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
/// Longueur du cache — relue par appel (atomique, pas de verrou).
static CLEN: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

std::thread_local! {
    /// Pile opérandes+locales partagée — réentrée gérée par
    /// `mem::replace` (le niveau imbriqué repart d'un Vec neuf).
    static STK: std::cell::RefCell<Vec<Value>> =
        std::cell::RefCell::new(Vec::with_capacity(256));
}

impl crate::vmc::C {
    pub fn emit(&mut self, i: Instr) -> u32 {
        self.ops.push(i);
        (self.ops.len() - 1) as u32
    }
    /// Écrit la cible d'un saut émis (Jmp/JmpIf*/Next).
    pub fn patch(&mut self, at: u32, to: u32) {
        match &mut self.ops[at as usize] {
            Instr::Jmp(t) | Instr::JmpIfF(t) | Instr::Next(_, t)
            | Instr::NextG(_, t) => *t = to,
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
    /// Store d'une variable nommée : slot local (fn) ou `StoreG`
    /// (module top-level — les variables y sont des globales).
    pub fn store_var(&mut self, n: &str, home: &Env) -> Option<()> {
        if self.is_top {
            let g = self.glob(n);
            self.emit(Instr::StoreG(g));
            Some(())
        } else {
            let s = self.slot(n, home)?;
            self.emit(Instr::Store(s));
            Some(())
        }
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
    use std::sync::atomic::Ordering;
    let t = CACHE.get_or_init(|| {
        let n = ctx.fns.len().max(64);
        CLEN.store(n, Ordering::Relaxed);
        RwLock::new((0..n).map(|_| OnceLock::new()).collect())
    });
    if i as usize >= CLEN.load(Ordering::Relaxed) {
        let mut g = t.write().unwrap();
        g.resize_with(i as usize + 64, OnceLock::new);
        CLEN.store(g.len(), Ordering::Relaxed);
    }
    t.read().unwrap()[i as usize]
        .get_or_init(|| {
            // Compile déterministe : env de DÉFINITION (`home_of`),
            // pas celui de l'appelant — le résultat garde `home`.
            let cenv = ctx.rt.home_of(i).unwrap_or_else(|| env.clone());
            crate::vmc::compile(ctx, i, &cenv).map(Arc::new)
        })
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
    if args.len() > c.nslots as usize {
        return None;
    }
    Some(run_compiled(ctx, env, &c, args, line))
}

/// Exécute une fn déjà compilée sur la pile partagée.
pub(crate) fn run_compiled(
    ctx: &Ctx,
    env: &Env,
    c: &Arc<Compiled>,
    args: &[Value],
    line: u32,
) -> Result<Value, EvalError> {
    STK.with(|s| {
        // `Vec::new()` (pas with_capacity) : la cell garde une pile
        // VIDE pendant l'appel — les appels imbriqués créent la
        // leur ; au retour la plus grande reste poolée.
        let mut v = std::mem::replace(&mut *s.borrow_mut(), Vec::new());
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
    })
}
