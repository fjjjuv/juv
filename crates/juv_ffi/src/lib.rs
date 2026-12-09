//! `libjuv` — pont natif des apps Juv embarquées (M9).
//!
//! Une seule petite surface C ABI, utilisable depuis :
//!  - Android : JNI (`com.juv.runtime.JuvBridge` généré par `juv build`)
//!  - iOS/macOS : bridging header `juvapp.h` (Swift/ObjC appellent le C)
//!  - desktop : n'importe quel lanceur C (`juv_app_start/hook/stop`)
//!
//! Cycle de vie : `juv_app_start(dir, main)` lance l'app sur un
//! thread dédié (corps du module exécuté, `on_start` émis), puis
//! `juv_app_hook("on_pause")` etc. appellent les fns Juv du même nom.

mod jni;

use std::ffi::{c_char, CStr, CString};
use std::path::Path;
use std::sync::{Mutex, OnceLock};

use juv_eval::AppSession;

static APP: OnceLock<Mutex<Option<AppSession>>> = OnceLock::new();
static ERR: OnceLock<Mutex<CString>> = OnceLock::new();

fn slot() -> &'static Mutex<Option<AppSession>> {
    APP.get_or_init(|| Mutex::new(None))
}

fn set_err(e: impl std::fmt::Display) {
    let c = CString::new(e.to_string())
        .unwrap_or_else(|_| CString::new("erreur inconnue").unwrap());
    *ERR.get_or_init(|| Mutex::new(CString::new("").unwrap()))
        .lock()
        .unwrap() = c;
}

/// C string → &str UTF-8 (tolérant : null/invalides → "").
unsafe fn cstr<'a>(p: *const c_char) -> &'a str {
    if p.is_null() { "" } else { CStr::from_ptr(p).to_str().unwrap_or("") }
}

pub(crate) fn start_impl(dir: &str, main: &str) -> i32 {
    let main = if main.is_empty() { "main.juv" } else { main };
    match AppSession::start(Path::new(dir), main) {
        Ok(s) => {
            *slot().lock().unwrap() = Some(s);
            0
        }
        Err(e) => {
            set_err(e);
            1
        }
    }
}

pub(crate) fn hook_impl(name: &str) {
    if let Some(s) = slot().lock().unwrap().as_ref() {
        s.hook(name);
    }
}

pub(crate) fn stop_impl() {
    if let Some(s) = slot().lock().unwrap().take() {
        s.stop();
    }
}

// ---- API C générique (iOS via juvapp.h, desktop, tests) ----

/// Démarre l'app Juv : `dir` = dossier contenant `main` (défaut
/// `main.juv`). 0 = ok ; 1 = erreur (message via `juv_last_error`).
#[no_mangle]
pub extern "C" fn juv_app_start(dir: *const c_char, main: *const c_char) -> i32 {
    start_impl(unsafe { cstr(dir) }, unsafe { cstr(main) })
}

/// Émet un hook de cycle de vie (`on_pause`, `on_resume`, `on_usb`…).
#[no_mangle]
pub extern "C" fn juv_app_hook(name: *const c_char) {
    hook_impl(unsafe { cstr(name) });
}

/// Arrêt propre de la session applicative.
#[no_mangle]
pub extern "C" fn juv_app_stop() {
    stop_impl();
}

/// Dernier message d'erreur (pointeur valide jusqu'au prochain appel
/// fautif — ne pas libérer).
#[no_mangle]
pub extern "C" fn juv_last_error() -> *const c_char {
    ERR.get_or_init(|| Mutex::new(CString::new("").unwrap()))
        .lock()
        .unwrap()
        .as_ptr()
}
