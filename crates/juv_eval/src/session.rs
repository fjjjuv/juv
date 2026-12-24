//! Persistent evaluation session — the REPL's core.
//!
//! The GSP is **append-only**: each input is lowered into the
//! same graph (stable NodeIds, dedup between lines — typing
//! `x+1` ten times adds only one node). The environment survives
//! between inputs. It's the embryo of "total incremental compilation".

use crate::env::Env;
use crate::error::Flow;
use crate::eval_expr::Ctx;
use crate::eval_stmt::{
    build_resolve, collect_fns_pub as collect_fns, register_fn_values, run_block,
};
use crate::value::Value;
use juv_gsp::{Graph, NodeId, NodeKind};

/// A session: cumulative graph + persistent global scope.
pub struct Session {
    pub g: Graph,
    env: Env,
    rt: crate::rt::Rt,
    base: std::path::PathBuf,
}

impl Default for Session {
    fn default() -> Self {
        Self::new()
    }
}

impl Session {
    pub fn new() -> Self {
        Self::at(std::path::PathBuf::from("."))
    }

    /// Session with a base directory for `import`s.
    pub fn at(base: std::path::PathBuf) -> Self {
        crate::init_parallelism();
        Self {
            g: Graph::new(),
            env: Env::root(),
            rt: crate::rt::Rt::new(),
            base,
        }
    }

    /// Evaluates a source fragment: parse, lower into the
    /// persistent graph, run the statements. Already-registered
    /// functions stay; new ones are added.
    /// Returns the last expression's value (REPL echo).
    pub fn eval_source(&mut self, src: &str) -> Result<Option<String>, String> {
        let module = juv_syntax::parse_source(src).map_err(|e| e.to_string())?;
        // Pre-pass: import files BEFORE collecting fns
        crate::imports::resolve_imports(
            &mut self.g,
            &module,
            &self.base,
            &mut self.rt.roots,
        )
        .map_err(|e| e.to_string())?;
        let fi = self.g.file_idx("<session>");
        let root = juv_gsp::lower_module_at(&mut self.g, &module, fi);
        let fns = collect_fns(&self.g);
        register_fn_values(&self.env, &self.g, &fns);
        let resolve = build_resolve(&self.g, &fns);
        let ctx = Ctx { g: &self.g, fns: &fns, resolve: &resolve, rt: &self.rt };
        if let NodeKind::Module(stmts) = self.g.kind(root) {
            let flow = run_block(&ctx, &self.env, stmts)
                .map_err(|e| {
                    if e.propagate {
                        return juv_rt::terr!("? outside function", "? hors fonction");
                    }
                    e.to_string()
                })?;
            if self.rt.yields_len() > 0 {
                return Err(juv_rt::terr!("yield outside function", "yield hors fonction"));
            }
            return match flow {
                Flow::Normal(Value::None) => Ok(None),
                Flow::Normal(v) => Ok(Some(format!("{v}"))),
                Flow::Return(_) | Flow::TailCall(_) => {
                    Err(juv_rt::terr!("return outside function", "return hors fonction"))
                }
                Flow::Break | Flow::Continue => {
                    Err(juv_rt::terr!("break/continue outside loop", "break/continue hors boucle"))
                }
            };
        }
        Ok(None)
    }

    /// Graph access (for `juv graph`, debug, metrics).
    pub fn graph(&self) -> &Graph {
        &self.g
    }

    /// Root NodeId of the last evaluated module (if needed).
    pub fn root(&self) -> Option<NodeId> {
        self.g.root
    }

    /// Saves the GSP to disk (JUVG1 format).
    pub fn save_graph(&self, path: &str) -> Result<(), String> {
        let mut f = std::fs::File::create(path).map_err(|e| e.to_string())?;
        let mut w = std::io::BufWriter::new(&mut f);
        juv_gsp::persist::save(&self.g, &mut w).map_err(|e| e.to_string())?;
        use std::io::Write;
        w.flush().map_err(|e| e.to_string())
    }

    /// Replaces the GSP with a file's (env is kept;
    /// functions are re-resolved at the next evaluation).
    pub fn load_graph(&mut self, path: &str) -> Result<(), String> {
        let f = std::fs::File::open(path).map_err(|e| e.to_string())?;
        let mut r = std::io::BufReader::new(f);
        self.g = juv_gsp::persist::load(&mut r).map_err(|e| e.to_string())?;
        // Closures, homes and module envs pointed to the OLD
        // graph: stale NodeIds → a fresh Rt resets everything.
        self.rt = crate::rt::Rt::new();
        Ok(())
    }
}
