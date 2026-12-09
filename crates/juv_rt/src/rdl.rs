//! `dlopen` maison pour juv_rt (DX.4) — zéro crate :
//! `LoadLibraryA`/`GetProcAddress` sous Windows, `dlopen`/`dlsym`
//! POSIX. Même patron que `juv_cgen::sysdl`, en autonome.

use std::ffi::{c_char, c_void, CString};

#[cfg(windows)]
mod imp {
    use super::*;
    extern "system" {
        fn LoadLibraryA(n: *const c_char) -> *mut c_void;
        fn GetProcAddress(h: *mut c_void, n: *const c_char) -> *mut c_void;
    }
    pub fn open(n: &str) -> *mut c_void {
        unsafe { LoadLibraryA(CString::new(n).unwrap().as_ptr()) }
    }
    pub fn sym(h: *mut c_void, n: &str) -> *mut c_void {
        unsafe { GetProcAddress(h, CString::new(n).unwrap().as_ptr()) }
    }
}

#[cfg(not(windows))]
mod imp {
    use super::*;
    extern "C" {
        fn dlopen(n: *const c_char, f: i32) -> *mut c_void;
        fn dlsym(h: *mut c_void, n: *const c_char) -> *mut c_void;
    }
    const RTLD_NOW: i32 = 2;
    pub fn open(n: &str) -> *mut c_void {
        unsafe { dlopen(CString::new(n).unwrap().as_ptr(), RTLD_NOW) }
    }
    pub fn sym(h: *mut c_void, n: &str) -> *mut c_void {
        unsafe { dlsym(h, CString::new(n).unwrap().as_ptr()) }
    }
}

/// Charge la première librairie candidate disponible.
pub fn open_first(names: &[&str]) -> Option<*mut c_void> {
    names.iter().map(|n| imp::open(n)).find(|h| !h.is_null())
}

/// Symbole → pointeur de fonction (None si absent).
pub fn pfn(h: *mut c_void, n: &str) -> Option<*mut c_void> {
    if h.is_null() {
        return None;
    }
    let p = imp::sym(h, n);
    (!p.is_null()).then_some(p)
}
