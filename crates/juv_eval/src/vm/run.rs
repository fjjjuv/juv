//! `run_at` — the frame loop (split from vm.rs, <=150 lines).
//!
//! D1: error paths get patched with `locs[pc]` via `patchd` —
//! the table lookup runs ONLY on failure (map_err), never per-op.

use crate::env::Env;
use crate::error::EvalError;
use crate::eval_expr::Ctx;
use crate::value::Value;
use super::{err, Fr, Compiled, Instr, MAXD};

/// `locs[pc]` patched onto the error, frame `line` as fallback.
fn patchd(mut e: EvalError, cur: &Compiled, pc: usize, line: u32) -> EvalError {
    let l = cur.locs.get(pc).copied().unwrap_or_default();
    crate::error::patch_loc(&mut e, if l.line > 0 { l } else { juv_gsp::Loc { line, ..l } });
    e
}

/// A frame's loop: locals = `v[base..base+nslots]`. `Call`
/// pushes an `Fsv` (vmstk) and continues in THIS loop; `Ret`
/// pops — zero Rust recursion per VM→VM call (flatten call).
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
    // Current frame (TCall replaces it — `&'static`: direct copy,
    // env stays Cow since its Owned is required).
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
                crate::vmg::loadg(ctx, &cenv, &cur, *n as usize, &mut fr, 0)
                    .map_err(|e| patchd(e, cur, pc, line))?;
            }
            Instr::Bin(op) => crate::dunder2::stk_bin(ctx, &cenv, *op, &mut fr, 0)
                .map_err(|e| patchd(e, cur, pc, line))?,
            Instr::SBinK(s, k, op) => { let l = fr.get(*s); let r = if matches!(l, Value::Object(_)) { crate::dunder2::sbin(ctx, &cenv, *op, l, Value::Int(*k)) } else { crate::nump::slot_bin_i(*op, &fr, *s, *k, 0) }.map_err(|e| patchd(e, cur, pc, line))?; fr.push(r); }
            Instr::SBin2(a, b, op) => { let (l, r) = (fr.get(*a), fr.get(*b)); let r = if matches!(l, Value::Object(_)) || matches!(r, Value::Object(_)) { crate::dunder2::sbin(ctx, &cenv, *op, l, r) } else { crate::nump::slot_bin(*op, &fr, *a, *b, 0) }.map_err(|e| patchd(e, cur, pc, line))?; fr.push(r); }
            Instr::Jmp(t) => jmp = Some(*t as usize),
            Instr::JmpIfF(t) => { if !fr.pop().truthy() { jmp = Some(*t as usize); } }
            Instr::Call(n) => match crate::vmt::call(
                ctx, &cenv, &mut fr, *n as usize, 0,
            ).map_err(|e| patchd(e, cur, pc, line))? {
                crate::vmt::Ck::Done => {}
                crate::vmt::Ck::Push(c2, fe, fpos) => {
                    if !frames.fits(depth) {
                        return Err(patchd(
                            err(
                                juv_rt::terr!("recursion too deep (max {MAXD})", "récursion trop profonde (max {MAXD})"),
                                0,
                            ),
                            cur, pc, line,
                        ));
                    }
                    frames.call(
                        &mut fr, cur, cenv.clone().into_owned(),
                        pc + 1, fpos, c2,
                    );
                    crate::dunder3::push_super(c2.fclass);
                    cur = c2;
                    cenv = std::borrow::Cow::Owned(fe);
                    pc = 0;
                    continue;
                }
            },
            Instr::TCall(n) => {
                let fb = fr.base;
                match crate::vmtc::tcall(ctx, &cenv, &mut fr, *n as usize, fb, 0).map_err(|e| patchd(e, cur, pc, line))? {
                    crate::vmtc::Tc::Ret(x) => {
                        if frames.0.is_empty() {
                            return Ok(x);
                        }
                        crate::dunder3::pop_super();
                        let f = frames.ret(&mut fr, x).unwrap();
                        (cur, cenv, pc) = (f.0, f.1, f.2);
                        continue;
                    }
                    crate::vmtc::Tc::Tail(c2, fe) => {
                        crate::dunder3::swap_super(c2.fclass);
                        tail = Some((c2, fe));
                    }
                }
            }
            Instr::Ret => {
                let x = fr.pop();
                if frames.0.is_empty() {
                    return Ok(x);
                }
                crate::dunder3::pop_super();
                let f = frames.ret(&mut fr, x).unwrap();
                (cur, cenv, pc) = (f.0, f.1, f.2);
                continue;
            }
            Instr::Pop => { fr.pop(); }
            Instr::Nop => {}
            // Iter/Next/PopIter + conteneurs/objets/effets → vmr.rs
            op => {
                jmp = crate::vmr::misc(ctx, &cenv, &cur, op, &mut fr, 0)
                    .map_err(|e| patchd(e, cur, pc, line))?;
            }
        }
        if let Some((c2, fe)) = tail {
            cur = c2;
            cenv = std::borrow::Cow::Owned(fe);
            pc = 0;
            continue;
        }
        // DX.2 — `timeout` deadline: checked on backward
        // jumps (back-edges = loops) + calls (vmt/call_fn).
        if let Some(t) = jmp {
            if t < pc && crate::deadline::hit() {
                return Err(patchd(err("délai dépassé (timeout)", 0), cur, pc, line));
            }
            pc = t;
        } else {
            pc += 1;
        }
    }
}
