//! Chargement natif + registre des fns compilées.
//!
//! FFI direct vers l'OS (zéro crate) : `LoadLibrary`/`GetProcAddress`
//! (Windows) ou `dlopen`/`dlsym` (Unix, libdl≈libc récente). Les fns
//! sont `extern "C" int64_t f(int64_t…)` — **ABI universelle** : tout
//! paramètre et tout retour est un slot i64 (floats = bit-patterns).
//! L'arité 0..=4 est dispatchée par transmutation sur le bon type de
//! pointeur de fonction.

use crate::ty::Ty;
use std::collections::HashMap;
use std::ffi::{c_void, CString};
use std::path::Path;
use std::sync::Mutex;

#[cfg(windows)]
mod sys {
    use std::ffi::{c_char, c_void};
    extern "C" {
        pub fn LoadLibraryA(name: *const c_char) -> *mut c_void;
        pub fn GetProcAddress(lib: *mut c_void, name: *const c_char)
            -> *mut c_void;
    }
}

#[cfg(unix)]
mod sys {
    use std::ffi::{c_char, c_void};
    #[link(name = "dl")]
    extern "C" {
        pub fn dlopen(name: *const c_char, mode: i32) -> *mut c_void;
        pub fn dlsym(lib: *mut c_void, name: *const c_char) -> *mut c_void;
    }
    pub const RTLD_NOW: i32 = 2;
}

fn open(path: &Path) -> *mut c_void {
    let s = CString::new(path.to_string_lossy().as_bytes()).unwrap();
    #[cfg(windows)]
    unsafe {
        sys::LoadLibraryA(s.as_ptr())
    }
    #[cfg(unix)]
    unsafe {
        sys::dlopen(s.as_ptr(), sys::RTLD_NOW)
    }
}

fn sym(lib: *mut c_void, name: &str) -> *mut c_void {
    let s = CString::new(name).unwrap();
    #[cfg(windows)]
    unsafe {
        sys::GetProcAddress(lib, s.as_ptr())
    }
    #[cfg(unix)]
    unsafe {
        sys::dlsym(lib, s.as_ptr())
    }
}

/// Fn native : pointeur (en usize → Send/Sync), kinds des params
/// (codegen ; vide = foreign à marshalling dynamique), kind du
/// retour. Le handle de lib est gardé chargé (leak assumé).
struct Nat {
    ptr: usize,
    params: Vec<Ty>,
    arity: usize,
    ret: Ty,
    /// `foreign` : params libres (kinds décidés à l'appel runtime).
    foreign: bool,
}

static NATIVES: Mutex<Option<(HashMap<String, Nat>, usize)>> =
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

/// Appel natif sur args déjà convertis en i64 (bits/pointeurs) :
/// `Some(i64)` = résultat brut (à réinterpréter selon `native_sig().1`).
/// `None` si arité hors 0..=8 → l'interpréteur reprend la main.
pub fn call(name: &str, args: &[i64]) -> Option<i64> {
    let g = NATIVES.lock().unwrap();
    let (map, _) = g.as_ref()?;
    let n = map.get(name)?;
    if n.arity != args.len() || args.len() > 8 {
        return None;
    }
    Some(dispatch(n.ptr, args))
}

fn dispatch(p: usize, a: &[i64]) -> i64 {
    type F = extern "C" fn(i64, i64, i64, i64, i64, i64, i64, i64) -> i64;
    unsafe {
        let f: F = std::mem::transmute(p);
        // ABI C : les params au-delà de l'arité réelle sont ignorés.
        let pad = |i: usize| a.get(i).copied().unwrap_or(0);
        match a.len() {
            0 => std::mem::transmute::<_, extern "C" fn() -> i64>(p)(),
            1 => std::mem::transmute::<_, extern "C" fn(i64) -> i64>(p)(a[0]),
            2 => std::mem::transmute::<_, extern "C" fn(i64, i64) -> i64>(p)(
                a[0], a[1],
            ),
            3 => std::mem::transmute::<_, extern "C" fn(i64, i64, i64) -> i64>(
                p,
            )(a[0], a[1], a[2]),
            _ => f(
                a[0],
                a[1],
                a[2],
                a[3],
                pad(4),
                pad(5),
                pad(6),
                pad(7),
            ),
        }
    }
}
