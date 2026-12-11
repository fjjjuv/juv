//! Closure types — `Value::Closure(i)` is only an index into
//! `Rt` (per-run registry: no global state → no pollution
//! between parallel sessions/tests).
//!
//! Deux corps possibles :
//! - `Lambda(node)`: `lambda p: e` — one expression.
//! - `BoundFn(fn_index)` : un `def` exécuté — capture l'env de
//!   definition so a nested `def w` sees the parent's params
//!   (each execution produces a distinct closure).

use crate::env::Env;
use juv_gsp::NodeId;

/// Body of a `Closure` value — lambda or bound function.
#[derive(Clone, Copy)]
pub enum ClosureBody {
    /// `lambda params: expr` — body = one expression
    Lambda(NodeId),
    /// executed `def` → env capture; the definition lives in
    /// `ctx.fns[fn_index]` (params/defaults/corps partagés).
    BoundFn(u32),
    /// Enveloppe `memoize(f)` (DX.2) — l'env capturé porte
    /// `__memo_f` (internal fn) and `__memo_c` (cache dict);
    /// args pass raw, without param binding.
    Memo,
}

/// Closure definition: params + body + captured env (free
/// names resolve in that env, not the call site — lexical
/// lexicale).
pub struct ClosureDef {
    pub params: Vec<String>,
    pub body: ClosureBody,
    pub env: Env,
}
