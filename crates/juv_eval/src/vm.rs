//! VM bytecode (E2 suite v0) — fn `Func` → `Vec<Instr>` (vmc.rs),
//! machine à pile ; activée par `juv run --vm`. Hors sous-ensemble
//! → `None` → la fn reste interprétée. Bras « conteneurs/objets »
//! : `vmr.rs` ; appels (chaînage + TCO) : `vmt.rs` ; infra
//! (frames/pile/cache) : `vmf.rs`.
//!
//! Performance : **une seule pile d'opérandes partagée par thread**
//! — les `locals` d'une frame sont une fenêtre `[base, base+nslots)`
//! dessus ; `Call` vers une fn compilée chaîne une frame en place,
//! `TCall` la réutilise (TCO réelle). Cache = `Vec<OnceLock>`.

use crate::binop::apply_binop;
use crate::env::Env;
use crate::error::EvalError;
use crate::eval_expr::Ctx;
use crate::value::Value;
use juv_syntax::BinOp;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::Arc;

pub(crate) use crate::vmf::{call_vm, compiled, run_compiled};
pub(crate) use crate::vmi::{Fr, IterSt};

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
    StoreG(u16), NextG(u16, u32), Interp(u32),
    Ret, Pop, Iter, IterP, IterRange(u8), Next(u16, u32), PopIter, Nop,
}

pub struct Compiled {
    pub ops: Vec<Instr>,
    pub nslots: u16,
    pub names: Vec<String>,
    /// Env de définition (`home_of` résolu à la compile) — env des
    /// globales pour les frames chaînées quand rien n'est capturé.
    pub home: Env,
    /// Inline cache `LoadG` (par index de `names`) : `ic_val` =
    /// `kind<<32|idx` (1=Func, 2=Closure) ; `ic_gen` = génération
    /// `VGEN` au remplissage — invalide dès qu'une variable est
    /// réécrite, et non armé hors `home` (caps différents).
    pub ic_gen: Vec<AtomicU64>,
    pub ic_val: Vec<AtomicU64>,
}

static VM: AtomicBool = AtomicBool::new(false);
/// Garde récursion VM→VM (même seuil que l'interpréteur).
pub(crate) const MAXD: u32 = 5000;

pub fn set_vm(on: bool) { VM.store(on, Ordering::Relaxed); }
pub fn enabled() -> bool { VM.load(Ordering::Relaxed) }

pub(crate) fn err(msg: impl Into<String>, line: u32) -> EvalError {
    EvalError::new(msg.into(), line)
}

/// Boucle d'une frame : locals = `v[base..base+nslots]`.
pub(crate) fn run_at(
    ctx: &Ctx,
    env: &Env,
    c: &Arc<Compiled>,
    base: usize,
    v: &mut Vec<Value>,
    depth: u32,
    line: u32,
) -> Result<Value, EvalError> {
    let mut iters: Vec<IterSt> = Vec::new();
    let mut fr = Fr { v, base, top: base + c.nslots as usize, iters: &mut iters };
    // Frame courante (TCall la remplace) — Cow : zéro clone hors TCall.
    let mut cur: std::borrow::Cow<Arc<Compiled>> = std::borrow::Cow::Borrowed(c);
    let mut cenv: std::borrow::Cow<Env> = std::borrow::Cow::Borrowed(env);
    let mut pc = 0usize;
    loop {
        let mut jmp: Option<usize> = None;
        let mut tail: Option<(Arc<Compiled>, Env)> = None;
        match &cur.ops[pc] {
            Instr::Push(x) => fr.push(x.clone()),
            Instr::Load(s) => { let x = fr.get(*s); fr.push(x); }
            Instr::Store(s) => { let x = fr.pop(); fr.set(*s, x); }
            Instr::StoreG(n) => crate::vmg::storeg(&cenv, &cur, *n, &mut fr),
            Instr::LoadG(n) => {
                crate::vmg::loadg(ctx, &cenv, &cur, *n as usize, &mut fr, line)?;
            }
            Instr::Bin(op) => {
                let (r, l) = (fr.pop(), fr.pop());
                fr.push(apply_binop(*op, l, r, line)?);
            }
            Instr::SBinK(s, k, op) => {
                let r = apply_binop(*op, fr.get(*s), Value::Int(*k), line)?;
                fr.push(r);
            }
            Instr::SBin2(a, b, op) => {
                let (x, y) = (fr.get(*a), fr.get(*b));
                fr.push(apply_binop(*op, x, y, line)?);
            }
            Instr::Neg => {
                let x = match fr.pop() {
                    Value::Int(i) => Value::Int(i.wrapping_neg()),
                    Value::Float(f) => Value::Float(-f),
                    o => return Err(err(format!("-'x' impossible sur {}", o.type_name()), line)),
                };
                fr.push(x);
            }
            Instr::Not => { let x = fr.pop(); fr.push(Value::Bool(!x.truthy())); }
            Instr::ToBool => { let x = fr.pop(); fr.push(Value::Bool(x.truthy())); }
            Instr::Dup => {
                let x = fr.v.last().cloned().unwrap_or(Value::None);
                fr.push(x);
            }
            Instr::Jmp(t) => jmp = Some(*t as usize),
            Instr::JmpIfF(t) => {
                if !fr.pop().truthy() { jmp = Some(*t as usize); }
            }
            Instr::Call(n) => {
                crate::vmt::call(ctx, &cenv, &mut fr, *n as usize, depth, line, run_at)?;
            }
            Instr::TCall(n) => match crate::vmt::tcall(
                ctx, &cenv, &mut fr, *n as usize, base, line,
            )? {
                crate::vmt::Tc::Ret(x) => return Ok(x),
                crate::vmt::Tc::Tail(c2, fe) => tail = Some((c2, fe)),
            },
            Instr::Ret => return Ok(fr.pop()),
            Instr::Pop => {
                fr.pop();
            }
            Instr::Nop => {}
            // Iter/Next/PopIter + conteneurs/objets/effets → vmr.rs
            op => {
                jmp = crate::vmr::misc(ctx, &cenv, &cur, op, &mut fr, line)?;
            }
        }
        if let Some((c2, fe)) = tail {
            cur = std::borrow::Cow::Owned(c2);
            cenv = std::borrow::Cow::Owned(fe);
            pc = 0;
            continue;
        }
        pc = jmp.unwrap_or(pc + 1);
    }
}
