//! VM bytecode (E2 suite v0) — fn `Func` → `Vec<Instr>` (vmc.rs),
//! stack machine; enabled by `juv run --vm`. Outside the subset
//! → `None` → the fn stays interpreted. "Containers/objects" arm:
//! `vmr.rs`; calls (chaining + TCO): `vmt.rs`; infra
//! (frames/pile/cache) : `vmf.rs`.
//!
//! Performance: **one shared operand stack per thread** —
//! a frame's `locals` are a `[base, base+nslots)` window
//! over it; `Call` to a compiled fn chains a frame in place,
//! `TCall` reuses it (real TCO). Cache = `Vec<OnceLock>`.

use crate::error::EvalError;
use std::sync::atomic::{AtomicBool, Ordering};

pub(crate) use crate::vmf::{call_vm, compiled, run_compiled};
pub(crate) use crate::vmi::{Fr, IterSt};

pub(crate) use crate::vmty::{Compiled, Instr};

static VM: AtomicBool = AtomicBool::new(false);
/// VM→VM recursion guard (same threshold as the interpreter).
pub(crate) const MAXD: u32 = 5000;

pub fn set_vm(on: bool) { VM.store(on, Ordering::Relaxed); }
pub fn enabled() -> bool { VM.load(Ordering::Relaxed) }

pub(crate) fn err(msg: impl Into<String>, line: u32) -> EvalError {
    EvalError::new(msg.into(), line)
}


mod run;

pub(crate) use run::run_at;
