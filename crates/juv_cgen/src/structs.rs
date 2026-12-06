//! Layouts `foreign "lib": struct Name(f: ty, …)` (B8 suite).
//!
//! Un dict Juv dont le jeu de clés str égale un layout déclaré est
//! marshalé en buffer `i64*` des champs **dans l'ordre déclaré**
//! (passage par pointeur — la fn C prend `T*`/`void*`) ; float =
//! bit-pattern, bool = 0/1, str = `char*`. `-> NomDeStruct` =
//! pointeur `i64*` décodé en Dict.

use crate::ty::Ty;
use std::collections::BTreeSet;
use std::sync::Mutex;

/// Layouts déclarés — ordre d'insertion (le premier dont le jeu de
/// champs égale les clés du dict gagne au marshalling — déterministe).
static STRUCTS: Mutex<Vec<(String, Vec<(String, Ty)>)>> =
    Mutex::new(Vec::new());

/// Déclare un layout de struct (redéclaration = remplacement).
pub fn register_struct(name: &str, fields: Vec<(String, Ty)>) {
    let mut g = STRUCTS.lock().unwrap();
    if let Some(e) = g.iter_mut().find(|(n, _)| n == name) {
        e.1 = fields;
    } else {
        g.push((name.to_string(), fields));
    }
}

/// Champs d'un struct déclaré ; `None` = inconnu.
pub fn struct_fields(name: &str) -> Option<Vec<(String, Ty)>> {
    STRUCTS
        .lock()
        .unwrap()
        .iter()
        .find(|(n, _)| n == name)
        .map(|(_, f)| f.clone())
}

/// Premier layout dont le jeu de champs = `keys` (exact).
/// `Some((nom, champs_ordonnés))` ; `None` = aucun.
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
