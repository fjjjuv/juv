//! Inter-instance linking (T2) — component instances live
//! in `WPOOL` (global pool, `Rc<RefCell>`): `with` links a
//! module's `(module, name)` imports to another's export
//! instance. `try_borrow_mut` → réentrance croisée = `Err` nette.

use super::bin::V;
use super::run::Inst;
use std::collections::BTreeMap;
use std::sync::{Arc, Mutex, OnceLock};

/// `(md, nm)` of an import → instance index in `WPOOL`.
pub type Links = BTreeMap<(String, String), u32>;

static WPOOL: OnceLock<Mutex<Vec<Arc<Mutex<Inst>>>>> = OnceLock::new();

/// Pushes an `Inst` into the pool → its index (lifetime stable).
pub fn push(st: Inst) -> u32 {
    let p = WPOOL.get_or_init(|| Mutex::new(Vec::new()));
    let mut v = p.lock().unwrap();
    v.push(Arc::new(Mutex::new(st)));
    (v.len() - 1) as u32
}

/// `Arc` clone (no lock held during `exec`).
pub fn get(ix: u32) -> Option<Arc<Mutex<Inst>>> {
    let p = WPOOL.get_or_init(|| Mutex::new(Vec::new()));
    p.lock().unwrap().get(ix as usize).cloned()
}

/// `(kind, idx)` de l'export `nm` de l'instance `ix` (kind :
/// 0=func, 3=global…) — `None` if absent. Used by `with`/alias.
pub fn exp_of(ix: u32, nm: &str) -> Option<(u8, u32)> {
    let rc = get(ix)?;
    let st = rc.lock().ok()?;
    st.m.exps.get(nm).copied()
}

/// Value of a `(ix, gidx)` global — copy for `with` imports
/// (linked globals pass by value at instantiation).
pub fn glob_val(ix: u32, gidx: u32) -> Option<V> {
    let rc = get(ix)?;
    let st = rc.lock().ok()?;
    st.globs.get(gidx as usize).copied()
}

/// Calls export `nm` of pool instance `ix` — shared by
/// `icall`/`call_st` (imports liés) et `comp` (with/alias).
/// Sorts: kind 0 = function (local → exec, imported → relink),
/// kind 3 = global (refused: not callable).
pub fn call_export(ix: u32, nm: &str, args: Vec<V>, depth: u32)
    -> Result<Vec<V>, String>
{
    let rc = get(ix).ok_or(juv_rt::terr!("wasm: link to missing instance", "wasm : lien vers instance absente"))?;
    let mut st = rc
        .try_lock()
        .map_err(|_| "wasm : réentrance inter-instances")?;
    call_named(&mut st, nm, args, depth)
}

/// `nm` export of `st` → results (kind 0 only; the global is
/// copied at instantiation, not here).
pub fn call_named(st: &mut Inst, nm: &str, args: Vec<V>, depth: u32)
    -> Result<Vec<V>, String>
{
    let Some(&(k, g)) = st.m.exps.get(nm) else {
        return Err(juv_rt::terr!("wasm: missing export \"{nm}\"", "wasm : export « {nm} » absent"));
    };
    if k != 0 {
        return Err(juv_rt::terr!("wasm: export \"{nm}\" is not a function", "wasm : export « {nm} » n'est pas une fonction"));
    }
    match st.m.local(g as usize) {
        Some(l) => super::run::exec(st, l, args, depth + 1),
        None => call_imp(st, g as usize, args, depth),
    }
}

/// Call of `fimps[g]`: `with` link first, host (`host::call`)
/// else. `rs` tells whether a result must be pushed.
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
