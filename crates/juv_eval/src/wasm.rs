//! Host Wasm maison (T2) — `.wasm` → exports appelables sans
//! runtime externe (remplace le worker Node quand le module est
//! dans le sous-ensemble : imports refusés, mémoire ≤64 Mio,
//! opcodes MVP + conversions). `run::call` = point d'entrée.

pub mod bin;
pub mod bin2;
pub mod bin3;
pub mod call;
pub mod comp;
mod comp0;
pub mod comp2;
pub mod comp3;
mod comp4;
mod comp5;
mod comp6;
mod comp7;
mod comp8;
mod comp9;
mod comp10;
mod comp11;
mod comp12;
pub mod dec;
pub mod dec2;
pub mod host;
mod host2;
pub mod imps;
pub mod num;
pub mod num2;
mod num3;
pub mod ops;
pub mod ops2;
pub mod ops3;
pub mod ops4;
pub mod rd;
pub mod run;
pub mod run2;
pub mod run3;
pub mod run4;
pub mod wlink;

pub use call::call;
pub use imps::{enter, set_imp};
pub use run3::{mem_read, mem_write, set_global};
