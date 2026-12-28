//! juv_eval — Évaluateur causal (invention I-5).
//!
//! Execution order is derived from the data-dependency graph:
//! in `a + b`, `a` and `b` have no causal link → they can be
//! evaluated **in parallel automatically**. No `par`, `spawn`,
//! `await` in the language: parallelism emerges from the graph.
//!
//! Bounded parallelism budget ≈2× cores (1 core = sequential).

mod appsession;
mod binop;
mod binop2;
mod env;
mod error;
mod cgen;
mod cgen_fin;
mod cgsha;
mod deadline;
mod dunder;
mod dunder2;
mod dunder3;
pub mod cgen_hot;
mod cgen_preamble;
mod cgen_preamble2;
mod cgen_prescan;
mod closures;
mod eval_class;
mod eval_comp;
mod member;
mod eval_expr;
mod eval_slice;
mod eval_stmt;
mod caps;
mod capsw;
mod capspec;
mod cb;
mod fobj;
mod shm;
mod shmblk;
#[cfg(target_os = "android")]
mod shmand;
mod shmos;
mod shmt;
mod shmt2;
mod shmzt;
pub mod wasm;
mod langbridge;
mod langw_jvm;
mod langw_net;
mod langw_scripts;
mod langworker;
mod lib2;
mod ffcall;
mod ffstruct;
mod foreign;
mod hofs;
mod hofsort;
mod hofx;
mod jsbridge;
mod jsadd;
mod jsprop;
mod jvsrc;
mod cssrc;
mod jsworker;
mod json;
pub mod json_parse;
mod nump;
mod pybridge;
mod pyconv;
mod pyworker;
mod vm;
mod vmf;
mod vmfor;
mod vmg;
mod vmh;
mod vmi;
mod vmi2;
mod vmops;
mod vmp;
mod vmt;
mod vmtc;
mod vmty;
mod vmc;
mod vmr;
mod vms;
mod vmstk;
mod vmw;
mod vmx;
mod worker;
pub mod imports;
mod imports_resolve;
mod pool;
mod rt;
mod rt_sup;
mod session;
mod suggest;
mod traces;
mod value;
mod pwin;
mod srcfile;
pub use capsw::{capcost_load, capcost_snapshot};
pub use srcfile::read_source;
pub use pwin::snapshot_pwin;
pub use cgen::crystal_codegen;
pub use env::Env;
pub use error::EvalError;
pub use appsession::AppSession;
pub use eval_stmt::{run_module, run_module_at};
pub use session::Session;
pub use juv_rt::set_script_args;
pub use vm::set_vm;
pub use traces::{
    clear_crystal, crystal_map, dump as dump_traces, load_crystal,
    save as save_traces, set_crystal, set_cs_proofs, set_proofs, set_tracing,
    snapshot as snapshot_traces, snapshot_costs, snapshot_pf,
};
pub use value::{FnDef, Value};
pub(crate) use lib2::{ParSlot, try_take_slot};
pub use lib2::{init_parallelism, set_par_budget};
