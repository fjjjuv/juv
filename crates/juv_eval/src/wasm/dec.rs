//! Bytecode → `Vec<Op>` (T2) — cibles `end`/`else` résolues au
//! decoding: `Block`/`If` branch to `end`, `Loop` to its
//! `start` (its own index). Numerics = raw opcode grouped
//! by type (`I32(0x6a)` = i32.add) — dispatch in `ops.rs`.

use super::rd::R;

/// `memarg` : (memidx, offset).
pub type Ma = (u32, u32);

#[derive(Debug, Clone)]
pub enum Op {
    /// res = arité résultat du bloc (0/1 MVP), end = index post-End.
    Block { end: usize, res: usize },
    Loop,
    /// els = post-Else index (or `end` without else).
    If { els: usize, end: usize, res: usize },
    Else { end: usize }, // `else` marker → jump to `end`
    End,
    Br(u32), BrIf(u32), BrTab(Vec<u32>, u32), Return, Call(u32), CallI(u32),
    CallR(u32), CallRI(u32), // return_call/_indirect (= call+ret)
    TryT { end: usize, res: usize, cs: Vec<(u8, u32, u32)> },
    Throw(u32), // cs = clauses (kind 0/2, tag, label)
    Drop, Nop, Unr, Sel,
    LGet(u32), LSet(u32), LTee(u32), GGet(u32), GSet(u32),
    /// `memarg` = (memidx, offset) — align ignoré ; >0 multi-mém.
    I32Load(Ma), I64Load(Ma), F32Load(Ma), F64Load(Ma),
    I32Load8s(Ma), I32Load8u(Ma), I32Load16s(Ma), I32Load16u(Ma),
    I64Load8s(Ma), I64Load8u(Ma), I64Load16s(Ma), I64Load16u(Ma),
    I64Load32s(Ma), I64Load32u(Ma),
    I32Store(Ma), I64Store(Ma), F32Store(Ma), F64Store(Ma),
    I32Store8(Ma), I32Store16(Ma),
    I64Store8(Ma), I64Store16(Ma), I64Store32(Ma),
    /// Tables/refs — funcref = `I32(function index)`, -1 = null.
    TabGet, TabSet, TabInit(u32), TabDrop(u32), TabSize,
    TabGrow, TabFill, RefNull, RefIsNull, RefFunc(u32),
    /// Ops indexés mémoire : size/grow/init/copy/fill (memidx).
    MemSize(u32), MemGrow(u32),
    MemInit(u32, u32), DataDrop(u32), MemCopy(u32, u32),
    MemFill(u32), TabCopy,
    I32C(i32), I64C(i64), F32C(f32), F64C(f64),
    /// Numeric: raw opcode 0x45..=0xa6 grouped by type.
    I32(u8), I64(u8), F32(u8), F64(u8),
    Cv(u8), // conversion 0xa7..=0xc4 (sign-ext 0xc0+)
    Sat(u32), // troncature saturante `0xfc 0..7`
}

/// blocktype: -64 empty, negative valtype → 1 res., ≥0 index (refused).
fn btype(r: &mut R) -> Result<usize, String> {
    Ok(match r.i64()? {
        -64 => 0,
        -4..=-1 => 1,
        _ => return Err(juv_rt::terr!("wasm: func blocktype not supported", "wasm : blocktype fonction non supporté")),
    })
}

/// Decodes a function body — last `end` (0x0b) included.
pub fn ops(r: &mut R) -> Result<Vec<Op>, String> {
    let mut out: Vec<Op> = Vec::new();
    // (index op de bloc, index du marqueur Else éventuel).
    let mut open: Vec<(usize, Option<usize>)> = Vec::new();
    loop {
        let op = r.u8()?;
        let o = match op {
            0x00 => Op::Unr,
            0x01 => Op::Nop,
            0x02 | 0x03 | 0x04 => {
                let res = btype(r)?;
                open.push((out.len(), None));
                match op {
                    0x02 => Op::Block { end: usize::MAX, res },
                    0x03 => Op::Loop,
                    _ => Op::If { els: usize::MAX, end: usize::MAX, res },
                }
            }
            0x05 => {
                let Some(&(i, _)) = open.last() else {
                    return Err(juv_rt::terr!("wasm: `else` outside block", "wasm : `else` hors bloc"));
                };
                if !matches!(&out[i], Op::If { .. }) {
                    return Err(juv_rt::terr!("wasm: `else` without `if`", "wasm : `else` sans `if`"));
                }
                let mi = out.len();
                out.push(Op::Else { end: usize::MAX });
                if let Op::If { els, .. } = &mut out[i] {
                    *els = mi + 1;
                }
                open.last_mut().unwrap().1 = Some(mi);
                continue;
            }
            0x0b => {
                let Some((i, em)) = open.pop() else {
                    out.push(Op::End);
                    if !r.done() {
                        return Err(juv_rt::terr!("wasm: code after final `end`", "wasm : code après `end` final"));
                    }
                    return Ok(out);
                };
                let pos = out.len();
                match &mut out[i] {
                    Op::Block { end, .. } => *end = pos,
                    Op::TryT { end, .. } => *end = pos,
                    Op::If { els, end, .. } => {
                        *end = pos;
                        if *els == usize::MAX {
                            *els = pos;
                        }
                    }
                    Op::Loop => {}
                    _ => unreachable!(),
                }
                if let Some(mi) = em {
                    out[mi] = Op::Else { end: pos };
                }
                Op::End
            }
            0x0c => Op::Br(r.u32()?),
            0x0d => Op::BrIf(r.u32()?),
            0x0e => {
                let mut ls = Vec::new();
                for _ in 0..r.u32()? {
                    ls.push(r.u32()?);
                }
                Op::BrTab(ls, r.u32()?)
            }
            0x0f => Op::Return,
            0x10 => Op::Call(r.u32()?),
            0x11 => Op::CallI({ let t = r.u32()?; r.u8()?; t }),
            0x12 => Op::CallR(r.u32()?),
            0x13 => Op::CallRI({ let t = r.u32()?; r.u8()?; t }),
            0x08 => Op::Throw(r.u32()?),
            0x1f => {
                let res = btype(r)?;
                open.push((out.len(), None));
                Op::TryT { end: usize::MAX, res,
                    cs: super::dec2::tryt(r)? }
            }
            0x1a => Op::Drop,
            0x1b => Op::Sel,
            0x1c => {
                for _ in 0..r.u32()? {
                    r.u8()?;
                }
                Op::Sel
            }
            _ => super::dec2::op(r, op)?,
        };
        out.push(o);
    }
}
