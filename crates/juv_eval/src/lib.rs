//! juv_eval — Évaluateur causal (invention I-5).
//!
//! L'ordre d'exécution est dérivé du graphe de dépendances des données :
//! dans `a + b`, `a` et `b` n'ont pas de lien causal → ils peuvent être
//! évalués **en parallèle automatiquement**. Aucun `par`, `spawn`,
//! `await` dans le langage : le parallélisme émerge du graphe.
//!
//! Budget de parallélisme borné (≈2× cœurs) : sur 1 cœur, l'exécution
//! est simplement séquentielle — la scalabilité n'est pas une décision.

mod appsession;
mod binop;
mod env;
mod error;
mod cgen;
mod cgen_fin;
mod cgsha;
mod deadline;
pub mod cgen_hot;
mod cgen_preamble;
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
mod session;
mod traces;
mod value;

mod pwin;
pub use capsw::{capcost_load, capcost_snapshot};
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

use std::sync::atomic::{AtomicUsize, Ordering};

/// Budget global de tâches parallèles en vol.
/// `usize::MAX` = non initialisé (sera mis à 2×cœurs au premier run).
pub(crate) static PAR_BUDGET: AtomicUsize = AtomicUsize::new(usize::MAX);

/// Initialise le budget : ~2× le nombre de cœurs.
/// N'écrase pas un réglage explicite (`set_par_budget` / `--seq`).
pub fn init_parallelism() {
    let n = std::thread::available_parallelism()
        .map(|v| v.get())
        .unwrap_or(1);
    PAR_BUDGET
        .compare_exchange(usize::MAX, n * 2, Ordering::Relaxed, Ordering::Relaxed)
        .ok();
}

/// Force le budget parallèle (0 = totalement séquentiel). Benchmarks.
pub fn set_par_budget(n: usize) {
    PAR_BUDGET.store(n, Ordering::Relaxed);
}

/// Tente de réserver un slot parallèle. Le guard le rend à la fin.
pub(crate) struct ParSlot;

pub(crate) fn try_take_slot() -> Option<ParSlot> {
    loop {
        let b = PAR_BUDGET.load(Ordering::Relaxed);
        if b == 0 || b == usize::MAX {
            return None;
        }
        if b == 0 {
            return None;
        }
        if PAR_BUDGET
            .compare_exchange_weak(b, b - 1, Ordering::Relaxed, Ordering::Relaxed)
            .is_ok()
        {
            return Some(ParSlot);
        }
    }
}

impl Drop for ParSlot {
    fn drop(&mut self) {
        PAR_BUDGET.fetch_add(1, Ordering::Relaxed);
    }
}
