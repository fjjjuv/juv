//! Registre des fns natives compilées + `foreign`.
//!
//! Les fns sont `extern "C" int64_t f(int64_t…)` — **ABI universelle** :
//! tout paramètre et tout retour est un slot i64 (floats =
//! bit-patterns, listes = pointeurs `[err|len|cap|data]`). L'OS est
//! chargé via `sysdl` ; l'appel lui-même via `native_call::call`.

use crate::sysdl::{open, sym};
use crate::ty::Ty;
use std::collections::HashMap;
use std::path::Path;
use std::sync::Mutex;

/// Fn native : pointeur (en usize → Send/Sync), kinds des params
/// (codegen ; vide = foreign à marshalling dynamique), kind du
/// retour. Le handle de lib est gardé chargé (leak assumé).
pub(crate) struct Nat {
    pub ptr: usize,
    pub params: Vec<Ty>,
    pub arity: usize,
    pub ret: Ty,
    /// `foreign` : params libres (kinds décidés à l'appel runtime).
    pub foreign: bool,
    /// Codegen arité >8 : signature `int64_t f(int64_t* a)` —
    /// params passés par pointeur tableau (foreign jamais concerné :
    /// une vraie lib C garde sa signature varargs réelle → refus >8).
    pub arr: bool,
    /// Symbole `juv_get_err` de la même lib (contrats natifs) — 0 si
    /// absent (fn sans `requires`/`ensures` émis, ou lib foreign).
    pub err: usize,
}

pub(crate) static NATIVES: Mutex<Option<(HashMap<String, Nat>, usize)>> =
    Mutex::new(None);

/// Charge la bibliothèque et enregistre chaque `(nom_juv, nom_c,
/// params, ret)`. Retourne le nombre de fns enregistrées.
pub fn load_and_register(
    lib_path: &Path,
    fns: &[(String, String, Vec<Ty>, Ty)],
) -> usize {
    let lib = open(lib_path);
    if lib.is_null() {
        return 0;
    }
    let mut g = NATIVES.lock().unwrap();
    let (map, _) = g.get_or_insert_with(|| (HashMap::new(), 0));
    for (jname, cname, params, ret) in fns {
        let p = sym(lib, cname);
        if !p.is_null() {
            map.insert(
                jname.clone(),
                Nat {
                    ptr: p as usize,
                    arity: params.len(),
                    params: params.clone(),
                    ret: *ret,
                    foreign: false,
                    arr: params.len() > 8,
                    err: sym(lib, "juv_get_err") as usize,
                },
            );
        }
    }
    map.len()
}

/// `foreign "lib": f(a, b) -> ty` — ouvre `lib`, résout chaque
/// symbole `name`, les enregistre en FFI dynamique (arité déclarée,
/// kinds des args choisis au runtime). `Ok(manquants)` = lib chargée
/// mais ces symboles sont introuvables ; `Err` = lib illisible.
pub fn register_foreign(
    lib_path: &Path,
    decls: &[(String, usize, Ty)],
) -> Result<Vec<String>, ()> {
    let lib = open(lib_path);
    if lib.is_null() {
        return Err(());
    }
    let mut g = NATIVES.lock().unwrap();
    let (map, _) = g.get_or_insert_with(|| (HashMap::new(), 0));
    let mut missing = Vec::new();
    for (name, arity, ret) in decls {
        let p = sym(lib, name);
        if p.is_null() {
            missing.push(name.clone());
        } else {
            map.insert(
                name.clone(),
                Nat {
                    ptr: p as usize,
                    arity: *arity,
                    params: Vec::new(),
                    ret: *ret,
                    foreign: true,
                    arr: false,
                    err: 0,
                },
            );
        }
    }
    Ok(missing)
}

/// Signature d'une fn `foreign` : `(arité, ret)` ; `None` = pas FFI.
pub fn foreign_sig(name: &str) -> Option<(usize, Ty)> {
    let g = NATIVES.lock().unwrap();
    let (map, _) = g.as_ref()?;
    let n = map.get(name)?;
    n.foreign.then_some((n.arity, n.ret))
}

/// Signature native d'une fn : `(kinds des params, kind du retour)`.
/// `None` = non compilée. L'appelant convertit ses args en i64 selon
/// les kinds (Int → valeur, Bool → 0/1, Float → `to_bits`).
pub fn native_sig(name: &str) -> Option<(Vec<Ty>, Ty)> {
    let g = NATIVES.lock().unwrap();
    let (map, _) = g.as_ref()?;
    let n = map.get(name)?;
    if n.foreign {
        return None; // chemin FFI dynamique : `foreign_sig`
    }
    Some((n.params.clone(), n.ret))
}

/// I-6 suite — `refondre` côté natif : délie le symbole compilé
/// (le handle de la lib reste ouvert — unload = non trivial).
pub fn unregister(name: &str) -> bool {
    let mut g = NATIVES.lock().unwrap();
    g.as_mut()
        .map(|(map, _)| map.remove(name).is_some())
        .unwrap_or(false)
}
