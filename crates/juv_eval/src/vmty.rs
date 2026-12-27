//! VM types: `Instr` instruction set and `Compiled` fn
//! (declarations — the loop lives in `vm.rs`).

use crate::env::Env;
use crate::value::Value;
use juv_syntax::BinOp;
use std::sync::atomic::AtomicU64;

#[derive(Debug)]
pub enum Instr {
    Push(Value), Load(u16), Store(u16), LoadG(u16), Bin(BinOp),
    SBinK(u16, i64, BinOp), SBin2(u16, u16, BinOp), // peephole vmc
    CmpJ(u16, u16, BinOp, u32), CmpJK(u16, i64, BinOp, u32),
    SBin2St(u16, u16, BinOp, u16), SBinKSt(u16, i64, BinOp, u16),
    TCall(u8), // `return f(args)` → réutilise CETTE frame
    Neg, Not, ToBool, Dup,
    Jmp(u32), JmpIfF(u32),
    Call(u8), MCall(u16, u8), Idx, IdxSet, List(u16), Dict(u16),
    SetLit(u16), ToItems(u8), AttrGet(u16), AttrSet(u16),
    AssertChk(bool), RaiseOp, YieldOp, Prop, FStrN(u16),
    // Module top : vars = globales (env) ; Interp = stmt → interp.
    StoreG(u16), NextG(u16, u32), Interp(u32), Walrus(u16),
    Ret, Pop, Iter, IterP, IterRange(u8), Next(u16, u32), PopIter, Nop,
}

/// Typed register of a local slot: `t` 0 = canonical value in
/// `v[base+s]`, 1 = raw `i64` in `i`, 2 = raw `f64` in `f`.
/// Numeric paths read/write the raw — `Value` is
/// only materialized at boundaries (Load, calls, containers).
#[derive(Clone, Copy)]
pub struct TSlot {
    pub i: i64,
    pub f: f64,
    pub t: u8,
}
impl TSlot {
    pub const Z: TSlot = TSlot { i: 0, f: 0.0, t: 0 };
}

pub struct Compiled {
    pub ops: Vec<Instr>,
    /// Per-instruction source loc — parallel to `ops` (D1
    /// diagnostics). Peephole fills removed ops with `Nop`
    /// in place, so indices stay aligned without touching it.
    pub locs: Vec<juv_gsp::Loc>,
    pub nslots: u16,
    pub names: Vec<String>,
    /// Definition env (`home_of` resolved at compile) — globals env
    /// for chained frames when nothing is captured.
    pub home: Env,
    /// `LoadG` inline cache (per `names` index): `ic_val` =
    /// `kind<<32|idx` (1=Func, 2=Closure) ; `ic_gen` = génération
    /// `VGEN` at fill — invalid as soon as a variable is
    /// rewritten, and unarmed outside `home` (different caps).
    pub ic_gen: Vec<AtomicU64>,
    pub ic_val: Vec<AtomicU64>,
    /// Classe DÉFINISSANTE (méthodes) → curseur `super()` poussé
    /// à l'entrée de la frame (`Ck::Push`), `None` sinon.
    pub fclass: Option<u32>,
}
