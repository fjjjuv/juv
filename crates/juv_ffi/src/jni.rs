//! JNI Android — noms de symboles fixes `com.juv.runtime.JuvBridge`
//! (le Java généré par `juv build` déclare ces natives). Zéro crate
//! `jni` : navigation directe dans la vtable JNIEnv — son ordre est
//! figé par la spec depuis JNI 1.1 :
//!   167 NewStringUTF · 168 GetStringUTFLength
//!   169 GetStringUTFChars · 170 ReleaseStringUTFChars

use std::ffi::{c_char, c_void, CStr};

/// jstring Java → `String` Rust (GetStringUTFChars + release).
unsafe fn jstr(env: *mut c_void, s: *mut c_void) -> String {
    if env.is_null() || s.is_null() {
        return String::new();
    }
    let vt = *(env as *const *const *const c_void);
    type Get = unsafe extern "system" fn(*mut c_void, *mut c_void, *mut u8) -> *const c_char;
    type Rel = unsafe extern "system" fn(*mut c_void, *mut c_void, *const c_char);
    let get: Get = std::mem::transmute(vt.add(169).read());
    let p = get(env, s, std::ptr::null_mut());
    if p.is_null() {
        return String::new();
    }
    let r = CStr::from_ptr(p).to_string_lossy().into_owned();
    let rel: Rel = std::mem::transmute(vt.add(170).read());
    rel(env, s, p);
    r
}

#[no_mangle]
pub unsafe extern "system" fn Java_com_juv_runtime_JuvBridge_juvStart(
    env: *mut c_void,
    _cls: *mut c_void,
    dir: *mut c_void,
    main: *mut c_void,
) -> i32 {
    crate::start_impl(&jstr(env, dir), &jstr(env, main))
}

#[no_mangle]
pub unsafe extern "system" fn Java_com_juv_runtime_JuvBridge_juvHook(
    env: *mut c_void,
    _cls: *mut c_void,
    name: *mut c_void,
) {
    crate::hook_impl(&jstr(env, name));
}

#[no_mangle]
pub unsafe extern "system" fn Java_com_juv_runtime_JuvBridge_juvStop(
    _env: *mut c_void,
    _cls: *mut c_void,
) {
    crate::stop_impl();
}

/// jstring ← dernière erreur (NewStringUTF = index 167 de la vtable).
#[no_mangle]
pub unsafe extern "system" fn Java_com_juv_runtime_JuvBridge_juvLastError(
    env: *mut c_void,
    _cls: *mut c_void,
) -> *mut c_void {
    if env.is_null() {
        return std::ptr::null_mut();
    }
    let vt = *(env as *const *const *const c_void);
    type New = unsafe extern "system" fn(*mut c_void, *const c_char) -> *mut c_void;
    let new: New = std::mem::transmute(vt.add(167).read());
    let msg = crate::juv_last_error();
    new(env, if msg.is_null() { b"\0".as_ptr().cast() } else { msg })
}
