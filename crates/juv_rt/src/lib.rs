//! juv_rt — fonctions natives du langage.
//!
//! Les builtins sont des fonctions pures quand c'est possible ;
//! `print` est le seul effet de bord (canal I/O). Le runtime ne connaît
//! pas le type Value de juv_eval : il utilise sa propre `RtValue`
//! convertible — frontière propre pour le futur TMAD (I-3).

mod bigns;
mod bigfns;
mod bigops;
mod bigdiv;
mod tensaux;
mod tensf32;
mod tensg;
mod tensj;
mod tensi32;
mod tensns;
mod tensops;
mod agg;
mod buffns;
mod builtins;
mod cfn;
mod rfn;
mod rfn2;
mod collfns;
mod corefns;
mod dictfns;
mod fscsv;
mod fsfns;
mod httpc;
mod httpfns;
mod httpw;
mod iofns;
mod perm;
mod rdl;
mod sysfns;
mod jsonfns;
mod jsonlex;
mod jsfns;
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
pub use tensns::set_thook;
pub use iofns::set_script_args;
pub use rt_value::{JuvDict, JuvSet, RtKey, RtValue};
