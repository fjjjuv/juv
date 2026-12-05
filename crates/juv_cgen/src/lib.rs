//! `juv_cgen` — sortie de l'interpréteur, palier E2/H4.
//!
//! Les traces M4 marquent les fns **monomorphes int** ; celles dont le
//! corps tient dans le sous-ensemble supporté (`emit::emit_fn` rend
//! `None` sinon → l'appel reste interprété, préparant la déopt C9) sont
//! générées en C, compilées en bibliothèque partagée par le compilateur
//! C du système (`cc`/`gcc`/`clang`) et chargées via FFI
//! (`native::call`). Zéro dépendance externe.

mod build;
mod emit;
mod emit_expr;
mod emit_stmt;
mod native;

pub use build::{build_lib, lib_path_for};
pub use emit::emit_fn;
pub use native::{call as native_call, load_and_register};

/// Nom C sûr pour une fn Juv : `juv_` + alnum/underscore préservés.
pub fn c_name(juv_name: &str) -> String {
    let mut s = String::from("juv_");
    for c in juv_name.chars() {
        s.push(if c.is_ascii_alphanumeric() || c == '_' {
            c
        } else {
            '_'
        });
    }
    s
}
