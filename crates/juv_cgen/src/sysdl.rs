//! OS dynamic linking (zero crates): `LoadLibraryA`/`GetProcAddress`
//! (Windows) ou `dlopen`/`dlsym` (Unix, `#[link(dl)]`).

use std::ffi::{c_void, CString};
use std::path::Path;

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

/// Opens the library (`path` as lossy UTF-8 on Windows).
pub fn open(path: &Path) -> *mut c_void {
    // dlopen requires a '/' in the name — bare "f.cg.so" doesn't
    // search the cwd (ld.so.conf only). LoadLibrary does search it.
    #[cfg(unix)]
    let path = &path.canonicalize().unwrap_or_else(|_| path.to_path_buf());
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

/// Resolves a symbol (`""`/unknown → null).
pub fn sym(lib: *mut c_void, name: &str) -> *mut c_void {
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
