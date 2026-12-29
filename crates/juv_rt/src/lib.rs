//! juv_rt — fonctions natives du langage.
//!
//! Builtins are pure functions when possible;
//! `print` is the only side effect (I/O channel). The runtime doesn't
//! know juv_eval's Value type: it uses its own `RtValue`
//! convertible — clean boundary for the future TMAD (I-3).

pub mod lang;

mod bigns;
mod bigfns;
mod bigops;
mod bigdiv;
mod tensaux;
mod tensdot;
mod tensf32;
mod tensg;
mod tenshook;
mod tensj;
mod tensi32;
mod tensns;
mod tensops;
mod agg;
mod buffns;
mod builtins;
mod cfn;
mod rfmt;
mod rfmt2;
mod rfn;
mod rfn2;
mod collfns;
mod collfns2;
mod numfns2;
mod corefns;
mod corefns2;
mod dictfns;
mod fscsv;
mod fsfns;
mod fswalk;
#[cfg(any(target_os = "android", test))]
mod abridge;
mod httpc;
mod httpfns;
mod httpw;
mod iofns;
mod perm;
mod perm_wired;
#[cfg(not(target_os = "android"))]
mod rdl;
mod sysfns;
mod jsonfns;
mod jsonlex;
mod jsfns;
mod jsfns2;
mod jmath;
mod jre;
mod jrem;
mod jrep;
mod jrefns;
mod jrefns2;
mod jrep2;
mod jiter;
mod lfn;
mod jsmut;
mod jstrfns;
mod listfns;
mod numfns;
mod rt_fmt;
mod rt_value;
mod setfns;
mod strfns;
mod strfns2;

pub use builtins::{call_builtin, BUILTINS};
pub use iofns::set_dhook;
pub use perm::perm_table;
pub use tenshook::set_thook;
pub use iofns::set_script_args;
pub use rt_value::{JuvDict, JuvSet, RtKey, RtValue};
