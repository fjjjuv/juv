//! Liaison inter-instances (T2) — les instances de composant vivent
//! dans `WPOOL` (pool global, `Rc<RefCell>`) : `with` relie les
//! imports `(module, nom)` d'un module à l'export d'une autre
//! instance. `try_borrow_mut` → réentrance croisée = `Err` nette.

use super::bin::V;
use super::run::Inst;
use std::collections::BTreeMap;
use std::sync::{Arc, Mutex, OnceLock};

/// `(md, nm)` d'un import → index d'instance dans `WPOOL`.
pub type Links = BTreeMap<(String, String), u32>;

static WPOOL: OnceLock<Mutex<Vec<Arc<Mutex<Inst>>>>> = OnceLock::new();

/// Pousse une `Inst` dans le pool → son index (stable à vie).
pub fn push(st: Inst) -> u32 {
    let p = WPOOL.get_or_init(|| Mutex::new(Vec::new()));
    let mut v = p.lock().unwrap();
    v.push(Arc::new(Mutex::new(st)));
    (v.len() - 1) as u32
}

/// Clone du `Arc` (pas de verrou gardé pendant `exec`).
pub fn get(ix: u32) -> Option<Arc<Mutex<Inst>>> {
    let p = WPOOL.get_or_init(|| Mutex::new(Vec::new()));
    p.lock().unwrap().get(ix as usize).cloned()
}

/// `(kind, idx)` de l'export `nm` de l'instance `ix` (kind :
/// 0=func, 3=global…) — `None` si absent. Sert à `with`/alias.
pub fn exp_of(ix: u32, nm: &str) -> Option<(u8, u32)> {
    let rc = get(ix)?;
    let st = rc.lock().ok()?;
    st.m.exps.get(nm).copied()
}

/// Valeur d'une globale `(ix, gidx)` — copie pour les imports
/// `with` (les globales liées passent par valeur à l'instanciation).
pub fn glob_val(ix: u32, gidx: u32) -> Option<V> {
    let rc = get(ix)?;
    let st = rc.lock().ok()?;
    st.globs.get(gidx as usize).copied()
}

/// Appelle l'export `nm` de l'instance `ix` du pool — partagé par
/// `icall`/`call_st` (imports liés) et `comp` (with/alias).
/// Sorts : kind 0 = fonction (locale → exec, importée → relien),
/// kind 3 = global (refusé : pas appelable).
pub fn call_export(ix: u32, nm: &str, args: Vec<V>, depth: u32)
    -> Result<Vec<V>, String>
{
    let rc = get(ix).ok_or("wasm : lien vers instance absente")?;
    let mut st = rc
        .try_lock()
        .map_err(|_| "wasm : réentrance inter-instances")?;
    call_named(&mut st, nm, args, depth)
}

/// `nm` export de `st` → résultats (kind 0 seul ; le globale est
/// copiée à l'instanciation, pas ici).
pub fn call_named(st: &mut Inst, nm: &str, args: Vec<V>, depth: u32)
    -> Result<Vec<V>, String>
{
    let Some(&(k, g)) = st.m.exps.get(nm) else {
        return Err(format!("wasm : export « {nm} » absent"));
    };
    if k != 0 {
        return Err(format!("wasm : export « {nm} » n'est pas une fonction"));
    }
    match st.m.local(g as usize) {
        Some(l) => super::run::exec(st, l, args, depth + 1),
        None => call_imp(st, g as usize, args, depth),
    }
}

/// Appel de `fimps[g]` : lien `with` d'abord, hôte (`host::call`)
/// sinon. `rs` sert à savoir si un résultat doit être poussé.
pub fn call_imp(st: &mut Inst, g: usize, args: Vec<V>, depth: u32)
    -> Result<Vec<V>, String>
{
    let (md, nm, ty) = st.m.fimps[g].clone();
    if let Some(&ix) = st.link.get(&(md.clone(), nm.clone())) {
        return call_export(ix, &nm, args, depth + 1);
    }
    let rs = st.m.tys[ty as usize].1.first().copied().unwrap_or(0);
    let v = super::host::call(st, &md, &nm, &args, rs)?;
    Ok(if st.m.tys[ty as usize].1.is_empty() { vec![] } else { vec![v] })
}
