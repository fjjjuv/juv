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

use crate::env::Env;
use crate::error::EvalError;
use crate::eval_expr::Ctx;
use crate::value::Value;
use std::sync::atomic::{AtomicBool, Ordering};

pub(crate) use crate::vmf::{call_vm, compiled, run_compiled};
pub(crate) use crate::vmi::{Fr, IterSt};

pub(crate) use crate::vmty::{Compiled, Instr};

static VM: AtomicBool = AtomicBool::new(false);
/// Garde récursion VM→VM (même seuil que l'interpréteur).
pub(crate) const MAXD: u32 = 5000;

pub fn set_vm(on: bool) { VM.store(on, Ordering::Relaxed); }
pub fn enabled() -> bool { VM.load(Ordering::Relaxed) }

pub(crate) fn err(msg: impl Into<String>, line: u32) -> EvalError {
    EvalError::new(msg.into(), line)
}

/// Boucle d'une frame : locals = `v[base..base+nslots]`. `Call`
/// empile un `Fsv` (vmstk) et continue dans CETTE boucle ; `Ret`
/// dépile — zéro récursion Rust par appel VM→VM (flatten call).
pub(crate) fn run_at(
    ctx: &Ctx,
    env: &Env,
    c: &'static Compiled,
    base: usize,
    v: &mut Vec<Value>,
    regs: &mut Vec<crate::vmty::TSlot>,
    depth: u32,
    line: u32,
) -> Result<Value, EvalError> {
    let mut frames = crate::vmstk::Frames(Vec::new());
    let mut fr = Fr {
        v,
        regs,
        base,
        top: base + c.nslots as usize,
        iters: Vec::new(),
    };
    // Frame courante (TCall la remplace — `&'static` : copie directe,
    // l'env reste en Cow car son Owned est requis).
    let mut cur: &'static Compiled = c;
    let mut cenv: std::borrow::Cow<Env> = std::borrow::Cow::Borrowed(env);
    let mut pc = 0usize;
    loop {
        let mut jmp: Option<usize> = None;
        let mut tail: Option<(&'static Compiled, Env)> = None;
        match &cur.ops[pc] {
            Instr::Push(x) => fr.push(x.clone()),
            Instr::Load(s) => { let x = fr.get(*s); fr.push(x); }
            Instr::Store(s) => { let x = fr.pop(); fr.set(*s, x); }
            Instr::StoreG(n) => crate::vmg::storeg(&cenv, &cur, *n, &mut fr),
            Instr::Walrus(n) => crate::vmg::walrus(&cenv, &cur, *n, &mut fr),
            Instr::LoadG(n) => {
                crate::vmg::loadg(ctx, &cenv, &cur, *n as usize, &mut fr, line)?;
            }
            Instr::Bin(op) => crate::nump::stk_bin(*op, &mut fr, line)?,
            Instr::SBinK(s, k, op) => {
                let r = crate::nump::slot_bin_i(*op, &fr, *s, *k, line)?;
                fr.push(r);
            }
            Instr::SBin2(a, b, op) => {
                let r = crate::nump::slot_bin(*op, &fr, *a, *b, line)?;
                fr.push(r);
            }
            Instr::Jmp(t) => jmp = Some(*t as usize),
            Instr::JmpIfF(t) => {
                if !fr.pop().truthy() { jmp = Some(*t as usize); }
            }
            Instr::Call(n) => match crate::vmt::call(
                ctx, &cenv, &mut fr, *n as usize, line,
            )? {
                crate::vmt::Ck::Done => {}
                crate::vmt::Ck::Push(c2, fe, fpos) => {
                    if !frames.fits(depth) {
                        return Err(err(
                            format!("récursion trop profonde (max {MAXD})"),
                            line,
                        ));
                    }
                    frames.call(
                        &mut fr, cur, cenv.clone().into_owned(),
                        pc + 1, fpos, c2,
                    );
                    cur = c2;
                    cenv = std::borrow::Cow::Owned(fe);
                    pc = 0;
                    continue;
                }
            },
            Instr::TCall(n) => {
                let fb = fr.base;
                match crate::vmt::tcall(ctx, &cenv, &mut fr, *n as usize, fb, line)? {
                    crate::vmt::Tc::Ret(x) => {
                        if frames.0.is_empty() {
                            return Ok(x);
                        }
                        let f = frames.ret(&mut fr, x).unwrap();
                        (cur, cenv, pc) = (f.0, f.1, f.2);
                        continue;
                    }
                    crate::vmt::Tc::Tail(c2, fe) => tail = Some((c2, fe)),
                }
            }
            Instr::Ret => {
                let x = fr.pop();
                if frames.0.is_empty() {
                    return Ok(x);
                }
                let f = frames.ret(&mut fr, x).unwrap();
                (cur, cenv, pc) = (f.0, f.1, f.2);
                continue;
            }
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
            cur = c2;
            cenv = std::borrow::Cow::Owned(fe);
            pc = 0;
            continue;
        }
        // DX.2 — deadline `timeout` : vérifiée sur les sauts en
        // arrière (back-edges = boucles) + appels (vmt/call_fn).
        if let Some(t) = jmp {
            if t < pc && crate::deadline::hit() {
                return Err(err("délai dépassé (timeout)", line));
            }
            pc = t;
        } else {
            pc += 1;
        }
    }
}
