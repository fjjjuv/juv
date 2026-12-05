//! Chargement natif + registre des fns compilées.
//!
//! FFI direct vers l'OS (zéro crate) : `LoadLibrary`/`GetProcAddress`
//! (Windows) ou `dlopen`/`dlsym` (Unix, libdl≈libc récente). Les fns
//! sont `extern "C" int64_t f(int64_t…)` — arité 0..=8 dispatchée par
//! transmutation sur le bon type de pointeur de fonction.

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

/// nom Juv → (pointeur de fonction en usize, arité) + handle de lib
/// gardée chargée (leak assumé — les fns vivent avec le processus).
/// `usize` au lieu de `*mut c_void` pour rester Send/Sync.
static NATIVES: Mutex<Option<(HashMap<String, (usize, usize)>, usize)>> =
    Mutex::new(None);

/// Charge la bibliothèque et enregistre `(nom_juv, nom_c, arité)` pour
/// chaque symbole résolu. Retourne le nombre de fns enregistrées.
pub fn load_and_register(
    lib_path: &Path,
    fns: &[(String, String, usize)],
) -> usize {
    let lib = open(lib_path);
    if lib.is_null() {
        return 0;
    }
    let mut map = HashMap::new();
    for (jname, cname, arity) in fns {
        let p = sym(lib, cname);
        if !p.is_null() {
            map.insert(jname.clone(), (p as usize, *arity));
        }
    }
    let n = map.len();
    *NATIVES.lock().unwrap() = Some((map, lib as usize));
    n
}

/// Appel natif : `Some(i64)` si `name` est compilé avec la bonne arité
/// (0..=4 en v0 — au-delà, `None` → l'interpréteur reprend la main).
pub fn call(name: &str, args: &[i64]) -> Option<i64> {
    let g = NATIVES.lock().unwrap();
    let (map, _) = g.as_ref()?;
    let (p, arity) = map.get(name)?;
    if *arity != args.len() || args.len() > 4 {
        return None; // arité >4 : v0 non dispatchée → interprété
    }
    Some(dispatch(*p, args))
}

fn dispatch(p: usize, a: &[i64]) -> i64 {
    unsafe {
        match a.len() {
            0 => std::mem::transmute::<_, extern "C" fn() -> i64>(p)(),
            1 => std::mem::transmute::<_, extern "C" fn(i64) -> i64>(p)(a[0]),
            2 => std::mem::transmute::<_, extern "C" fn(i64, i64) -> i64>(p)(
                a[0], a[1],
            ),
            3 => std::mem::transmute::<_, extern "C" fn(i64, i64, i64) -> i64>(
                p,
            )(a[0], a[1], a[2]),
            _ => std::mem::transmute::<
                _,
                extern "C" fn(i64, i64, i64, i64) -> i64,
            >(p)(a[0], a[1], a[2], a[3]),
        }
    }
}
