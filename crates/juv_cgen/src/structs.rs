//! Layouts `foreign "lib": struct Name(f: ty, …)` (B8 suite).
//!
//! A Juv dict whose str key set equals a declared layout is
//! marshalled into an `i64*` buffer of fields **in declared order**
//! (passed by pointer — the C fn takes `T*`/`void*`); float =
//! bit-pattern, bool = 0/1, str = `char*`. `-> NomDeStruct` =
//! `i64*` pointer decoded as Dict.

use crate::ty::Ty;
use std::collections::BTreeSet;
use std::sync::Mutex;

/// Declared layouts — insertion order (the first whose field
/// set equals the dict's keys wins at marshalling — deterministic).
static STRUCTS: Mutex<Vec<(String, Vec<(String, Ty)>)>> =
    Mutex::new(Vec::new());

/// Declares a struct layout (redeclaration = replacement).
pub fn register_struct(name: &str, fields: Vec<(String, Ty)>) {
    let mut g = STRUCTS.lock().unwrap();
    if let Some(e) = g.iter_mut().find(|(n, _)| n == name) {
        e.1 = fields;
    } else {
        g.push((name.to_string(), fields));
    }
}

/// Fields of a declared struct; `None` = unknown.
pub fn struct_fields(name: &str) -> Option<Vec<(String, Ty)>> {
    STRUCTS
        .lock()
        .unwrap()
        .iter()
        .find(|(n, _)| n == name)
        .map(|(_, f)| f.clone())
}

/// First layout whose field set = `keys` (exact).
/// `Some((name, ordered_fields))`; `None` = none.
pub fn struct_for_keys(
    keys: &BTreeSet<&str>,
) -> Option<(String, Vec<(String, Ty)>)> {
    STRUCTS
        .lock()
        .unwrap()
        .iter()
        .find(|(_, fs)| {
            fs.len() == keys.len()
                && fs.iter().all(|(f, _)| keys.contains(f.as_str()))
        })
        .map(|(n, fs)| (n.clone(), fs.clone()))
}
