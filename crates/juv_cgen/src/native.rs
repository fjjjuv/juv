//! Registry of compiled native fns + `foreign`.
//!
//! Fns are `extern "C" int64_t f(int64_t…)` — **universal ABI**:
//! every parameter and return is an i64 slot (floats =
//! bit-patterns, lists = `[err|len|cap|data]` pointers). The lib is
//! loaded via `sysdl`; the call itself via `native_call::call`.

use crate::sysdl::{open, sym};
use crate::ty::Ty;
use std::collections::HashMap;
use std::path::Path;
use std::sync::Mutex;

/// Native fn: pointer (as usize → Send/Sync), param kinds
/// (codegen; empty = foreign with dynamic marshalling), return
/// kind. The lib handle is kept loaded (accepted leak).
pub(crate) struct Nat {
    pub ptr: usize,
    pub params: Vec<Ty>,
    pub arity: usize,
    pub ret: Ty,
    /// `foreign`: free params (kinds decided at runtime call).
    pub foreign: bool,
    /// Codegen arity >8: signature `int64_t f(int64_t* a)` —
    /// params passed by array pointer (never for foreign:
    /// a real C lib keeps its real varargs signature → refuse >8).
    pub arr: bool,
    /// `juv_get_err` symbol of the same lib (native contracts) — 0 if
    /// absent (fn without emitted `requires`/`ensures`, or foreign lib).
    pub err: usize,
}

pub(crate) static NATIVES: Mutex<Option<(HashMap<String, Nat>, usize)>> =
    Mutex::new(None);

/// Loads the library and registers each `(juv_name, c_name,
/// params, ret)`. Returns the number of registered fns.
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

/// `foreign "lib": f(a, b) -> ty` — opens `lib`, resolves each
/// `name` symbol, registers them for dynamic FFI (declared arity,
/// arg kinds chosen at runtime). `Ok(missing)` = lib loaded
/// but these symbols not found; `Err` = unreadable lib.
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

/// Signature of a `foreign` fn: `(arity, ret)`; `None` = not FFI.
pub fn foreign_sig(name: &str) -> Option<(usize, Ty)> {
    let g = NATIVES.lock().unwrap();
    let (map, _) = g.as_ref()?;
    let n = map.get(name)?;
    n.foreign.then_some((n.arity, n.ret))
}

/// Native signature of a fn: `(param kinds, return kind)`.
/// `None` = not compiled. The caller converts its args to i64 per
/// the kinds (Int → value, Bool → 0/1, Float → `to_bits`).
pub fn native_sig(name: &str) -> Option<(Vec<Ty>, Ty)> {
    let g = NATIVES.lock().unwrap();
    let (map, _) = g.as_ref()?;
    let n = map.get(name)?;
    if n.foreign {
        return None; // chemin FFI dynamique : `foreign_sig`
    }
    Some((n.params.clone(), n.ret))
}

/// I-6 suite — native-side `refondre`: unlinks the compiled symbol
/// (the lib handle stays open — unload is non-trivial).
pub fn unregister(name: &str) -> bool {
    let mut g = NATIVES.lock().unwrap();
    g.as_mut()
        .map(|(map, _)| map.remove(name).is_some())
        .unwrap_or(false)
}
