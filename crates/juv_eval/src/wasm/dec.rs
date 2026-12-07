//! Bytecode → `Vec<Op>` (T2) — cibles `end`/`else` résolues au
//! décodage : `Block`/`If` branchent vers `end`, `Loop` vers son
//! `start` (son propre index). Numériques = opcode brut groupé
//! par type (`I32(0x6a)` = i32.add) — dispatch dans `ops.rs`.

use super::rd::R;

#[derive(Debug, Clone)]
pub enum Op {
    /// res = arité résultat du bloc (0/1 MVP), end = index post-End.
    Block { end: usize, res: usize },
    Loop,
    /// els = index post-Else (ou `end` sans else).
    If { els: usize, end: usize, res: usize },
    /// Marqueur `else` (branche then tombée) → saute à `end`.
    Else { end: usize },
    End,
    Br(u32), BrIf(u32), BrTab(Vec<u32>, u32), Return, Call(u32), CallI(u32),
    /// Appels terminaux `return_call`/`_indirect` (= call+ret).
    CallR(u32), CallRI(u32),
    /// `try_table` : `cs` = (kind 0/2, tag, label). `throw` déroule.
    TryT { end: usize, res: usize, cs: Vec<(u8, u32, u32)> },
    Throw(u32),
    Drop, Nop, Unr, Sel,
    LGet(u32), LSet(u32), LTee(u32), GGet(u32), GSet(u32),
    /// offset immédiat (align ignoré — natif peu aligné toléré).
    I32Load(u32), I64Load(u32), F32Load(u32), F64Load(u32),
    I32Load8s(u32), I32Load8u(u32), I32Load16s(u32), I32Load16u(u32),
    I64Load8s(u32), I64Load8u(u32), I64Load16s(u32), I64Load16u(u32),
    I64Load32s(u32), I64Load32u(u32),
    I32Store(u32), I64Store(u32), F32Store(u32), F64Store(u32),
    I32Store8(u32), I32Store16(u32),
    I64Store8(u32), I64Store16(u32), I64Store32(u32),
    MemSize, MemGrow,
    /// Tables/réfs — funcref = `I32(index fonction)`, -1 = null.
    TabGet, TabSet, TabInit(u32), TabDrop(u32), TabSize,
    TabGrow, TabFill, RefNull, RefIsNull, RefFunc(u32),
    MemInit(u32), DataDrop(u32), MemCopy, MemFill, TabCopy,
    I32C(i32), I64C(i64), F32C(f32), F64C(f64),
    /// Numérique groupé par type : opcode brut 0x45..=0xa6.
    I32(u8), I64(u8), F32(u8), F64(u8),
    /// Conversion : opcode brut 0xa7..=0xc4 (sign-ext 0xc0+).
    Cv(u8),
    /// Troncature saturante `0xfc 0..7`.
    Sat(u32),
}

/// blocktype : -64 vide, valtype négatif → 1 rés., ≥0 index (refusé).
fn btype(r: &mut R) -> Result<usize, String> {
    Ok(match r.i64()? {
        -64 => 0,
        -4..=-1 => 1,
        _ => return Err("wasm : blocktype fonction non supporté".into()),
    })
}

/// Décode un corps de fonction — dernier `end` (0x0b) inclus.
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
                    return Err("wasm : `else` hors bloc".into());
                };
                if !matches!(&out[i], Op::If { .. }) {
                    return Err("wasm : `else` sans `if`".into());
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
                        return Err("wasm : code après `end` final".into());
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
