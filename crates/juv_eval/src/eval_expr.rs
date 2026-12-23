//! Expression evaluation — this is where causality lives (I-5).
//!
//! `Binary { lhs, rhs }`: lhs and rhs are **causally independent**
//! → if the budget allows, rhs goes to another thread while
//! the current one evaluates lhs. Zero annotations, derived parallelism.
//!
//! Layout: `inner.rs` (the `NodeKind` dispatch), `ops.rs`
//! (binary/parallel/cmp/unary), `index.rs` (`o[i]`), `call.rs`
//! (fn calls + arg unpacking), `method.rs` (attr + method calls).

use crate::binop::apply_binop;
use crate::env::Env;
use crate::error::EvalError;
use crate::eval_stmt::call_fn;
use crate::value::{FnDef, Value};
use crate::{try_take_slot, ParSlot};
use juv_gsp::{Graph, NodeId, NodeKind};
use juv_syntax::{BinOp, UnOp};

mod call;
mod index;
mod inner;
mod method;
mod ops;

pub(crate) use index::index_val;
pub(crate) use inner::eval_inner;
pub(crate) use method::{attr_val, method_val};

/// Evaluation context: graph + fn table + frozen
/// global resolution map (lock-free reads under parallelism).
pub struct Ctx<'a> {
    pub g: &'a Graph,
    pub fns: &'a [FnDef],
    /// name → value for fns/builtins: lock-free resolution.
    pub resolve: &'a std::collections::HashMap<String, Value>,
    /// Roots of imported modules + cache of their envs.
    pub rt: &'a crate::rt::Rt,
}

/// Evaluates an expression (NodeId) in a scope — timed
/// wrapper (I-2: cost learned in real ns, under `juv trace`
/// only; otherwise = one atomic load).
pub fn eval_expr(ctx: &Ctx, env: &Env, id: NodeId) -> Result<Value, EvalError> {
    let t0 = crate::traces::cost_start();
    let r = eval_inner(ctx, env, id);
    crate::traces::cost_end(id, t0);
    // D1 diagnostics — error created with line only (or none):
    // fill `col`/`file` (and `line` when 0) from this node. Runs
    // at EVERY recursion level — the innermost frame wins, so
    // positions land on the true site, `return Err` exits too.
    r.map_err(|mut e| {
        crate::error::patch_loc(&mut e, ctx.g.get(id).span);
        e
    })
}

/// Error shorthand — `(msg, line)`.
pub(crate) fn err(msg: &str, line: u32) -> EvalError {
    EvalError::new(msg.to_string(), line)
}
