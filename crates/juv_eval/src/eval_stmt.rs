//! Statement evaluation and module execution.
//!
//! Two passes: (1) collect `def`s into the fn table,
//! (2) sequential execution of top-level statements.
//! Only `seq` imposes an explicit order; inner expressions
//! restent causalement parallélisables.
//!
//! Layout: `module`/`collect` (pass 1 + entries), `stmt`+`fndef`
//! (dispatch), `control`/`loops`/`bind`/`tryx`/`withset` (kinds),
//! `callfn`/`callframe`/`frame`/`tailcall` (call machinery),
//! `block`, `gpu`, `display` (helpers).

use crate::env::Env;
use crate::error::{EvalError, Flow};
use crate::eval_expr::{eval_expr, Ctx};
use crate::value::{FnDef, Value};
use juv_gsp::{Graph, NodeId, NodeKind};
use juv_rt::{call_builtin, BUILTINS};
use std::sync::Arc;

mod bind;
mod block;
mod callfn;
mod callframe;
mod collect;
mod control;
mod del;
mod display;
mod fndef;
mod frame;
mod gpu;
mod loops;
mod module;
mod pat;
mod stmt;
mod tailcall;
mod tryx;
mod withset;

pub(crate) use bind::*;
pub(crate) use block::*;
pub(crate) use callfn::*;
pub(crate) use callframe::*;
pub(crate) use collect::*;
pub(crate) use control::*;
pub(crate) use del::*;
pub(crate) use display::*;
pub(crate) use frame::*;
pub(crate) use gpu::*;
pub(crate) use loops::*;
pub use module::{run_module, run_module_at};
pub(crate) use module::*;
pub(crate) use stmt::*;
pub(crate) use tailcall::*;
pub(crate) use tryx::*;
pub(crate) use withset::*;
