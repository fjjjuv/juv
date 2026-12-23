//! Commandes du CLI : run / graph / lex.
//! (test and repl are in `testcmd.rs` and `repl.rs`.)
//!
//! Layout: `run` (the main command), `runflags` (flag parsing +
//! `.gspdb` cost/proof persistence), `misc` (graph/poly/opt/lex),
//! `trace` (execution recording).

use juv_eval::{run_module_at, set_par_budget};
use juv_gsp::{lower_module_at, Graph, NodeId};
use juv_syntax::{lex as lex_src, parse};
use std::path::Path;

mod misc;
mod run;
mod runflags;
mod trace;

pub use misc::{graph, lex, opt, poly};
pub use run::run;
pub use trace::trace;

/// Loads a file, parses and lowers it into the GSP.
/// Returns (graph, root) or an error code.
pub(crate) fn load(path: &str) -> Result<(Graph, NodeId), i32> {
    let src = std::fs::read_to_string(Path::new(path)).map_err(|e| {
        eprintln!("{} '{path}': {e}", crate::lang::t("cannot read", "impossible de lire"));
        2
    })?;
    let module = match juv_syntax::parse_source(&src) {
        Ok(m) => m,
        Err(e) => {
            crate::diag::report(path, e.span.line, e.span.col, &e.msg, None);
            return Err(1);
        }
    };
    let mut g = Graph::new();
    // Register the file first: node spans point back to `path`.
    let fi = g.file_idx(path);
    let root = lower_module_at(&mut g, &module, fi);
    Ok((g, root))
}
