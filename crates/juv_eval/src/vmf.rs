//! Infra runtime de la VM : frame `Fr`, pile partagée `STK`,
//! cache `compiled`, point d'entrée `call_vm`. La boucle vit dans
//! `vm.rs`, les appels dans `vmt.rs`.

use crate::env::Env;
use crate::error::EvalError;
use crate::eval_expr::Ctx;
use crate::value::Value;
use crate::vm::{run_at, Compiled};
use std::collections::HashMap;
use std::sync::atomic::{AtomicPtr, Ordering};
use std::sync::RwLock;

/// Cache lock-free des fns compilées : `&'static Compiled` (fuite
/// volontaire — entrées immuables, vivent autant que le processus).
/// Table fixe + palier `HashMap` pour les index hors bornes.
const CFAST: usize = 4096;
const NPTR: AtomicPtr<Compiled> = AtomicPtr::new(std::ptr::null_mut());
static CFN: [AtomicPtr<Compiled>; CFAST] = [NPTR; CFAST];
static CSLOW: std::sync::LazyLock<RwLock<HashMap<u32, &'static Compiled>>> =
    std::sync::LazyLock::new(|| RwLock::new(HashMap::new()));

std::thread_local! {
    /// Pile opérandes+locales partagée — réentrée gérée par
    /// `mem::replace` (le niveau imbriqué repart d'un Vec neuf).
    static STK: std::cell::RefCell<Vec<Value>> =
        std::cell::RefCell::new(Vec::with_capacity(256));
    /// Registres typés parallèles à `STK` (index absolu) — même
    /// protocole de réentrée que la pile de valeurs.
    static REGS: std::cell::RefCell<Vec<crate::vmty::TSlot>> =
        std::cell::RefCell::new(Vec::with_capacity(256));
}

/// Fn compilée — chemin chaud = 1 load atomique, zéro verrou ni
/// clone (`&'static` : les entrées ne sont jamais libérées).
pub(crate) fn compiled(ctx: &Ctx, i: u32, env: &Env) -> Option<&'static Compiled> {
    if let Some(slot) = CFN.get(i as usize) {
        let p = slot.load(Ordering::Acquire);
        if !p.is_null() {
            // SAFETY : `p` pointe un Compiled fui dans `CFN`,
            // immuable et jamais libéré tant que le processus vit.
            return Some(unsafe { &*p });
        }
    } else if let Some(&c) = CSLOW.read().unwrap().get(&i) {
        return Some(c);
    }
    // Compile déterministe : env de DÉFINITION (`home_of`), pas
    // celui de l'appelant — le résultat garde `home`.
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
    c: &'static Compiled,
    args: &[Value],
    line: u32,
) -> Result<Value, EvalError> {
    STK.with(|s| {
        REGS.with(|g| {
            // `Vec::new()` (pas with_capacity) : la cell garde une pile
            // VIDE pendant l'appel — les appels imbriqués créent la
            // leur ; au retour la plus grande reste poolée.
            let mut v = std::mem::replace(&mut *s.borrow_mut(), Vec::new());
            let mut rg = std::mem::replace(&mut *g.borrow_mut(), Vec::new());
            let base = v.len();
            v.extend_from_slice(args);
            v.resize(base + c.nslots as usize, Value::None);
            rg.truncate(base);
            rg.resize(base + c.nslots as usize, crate::vmty::TSlot::Z);
            let r = run_at(ctx, env, c, base, &mut v, &mut rg, 0, line);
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
