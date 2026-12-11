//! Ops mémoire (T2) — loads/stores 0x28..=0x3e. `memarg` =
//! `align offset` — align ignored (the host tolerates unaligned).

use super::dec::Op;
use super::rd::R;

/// `flags [memidx] offset` — bit 6 of `flags` = memidx present
/// (multi-mémoire) ; align (bits <6) ignoré.
fn memarg(r: &mut R) -> Result<super::dec::Ma, String> {
    let a = r.u32()?;
    Ok((if a & 0x40 != 0 { r.u32()? } else { 0 }, r.u32()?))
}

/// `r` positioned after opcode `op` (0x28..=0x3e).
pub fn mem(r: &mut R, op: u8) -> Result<Op, String> {
    Ok(match op {
        0x28 => Op::I32Load(memarg(r)?),
        0x29 => Op::I64Load(memarg(r)?),
        0x2a => Op::F32Load(memarg(r)?),
        0x2b => Op::F64Load(memarg(r)?),
        0x2c => Op::I32Load8s(memarg(r)?),
        0x2d => Op::I32Load8u(memarg(r)?),
        0x2e => Op::I32Load16s(memarg(r)?),
        0x2f => Op::I32Load16u(memarg(r)?),
        0x30 => Op::I64Load8s(memarg(r)?),
        0x31 => Op::I64Load8u(memarg(r)?),
        0x32 => Op::I64Load16s(memarg(r)?),
        0x33 => Op::I64Load16u(memarg(r)?),
        0x34 => Op::I64Load32s(memarg(r)?),
        0x35 => Op::I64Load32u(memarg(r)?),
        0x36 => Op::I32Store(memarg(r)?),
        0x37 => Op::I64Store(memarg(r)?),
        0x38 => Op::F32Store(memarg(r)?),
        0x39 => Op::F64Store(memarg(r)?),
        0x3a => Op::I32Store8(memarg(r)?),
        0x3b => Op::I32Store16(memarg(r)?),
        0x3c => Op::I64Store8(memarg(r)?),
        0x3d => Op::I64Store16(memarg(r)?),
        0x3e => Op::I64Store32(memarg(r)?),
        _ => unreachable!(),
    })
}

/// Decodes a simple op (≥0x20): locals/globals, tables/refs,
/// mémoire, constantes, groupes numériques et conversions.
pub fn op(r: &mut R, op: u8) -> Result<Op, String> {
    Ok(match op {
        0x20 => Op::LGet(r.u32()?),
        0x21 => Op::LSet(r.u32()?),
        0x22 => Op::LTee(r.u32()?),
        0x23 => Op::GGet(r.u32()?),
        0x24 => Op::GSet(r.u32()?),
        0x25 => Op::TabGet,
        0x26 => Op::TabSet,
        0x28..=0x3e => mem(r, op)?,
        0x3f => Op::MemSize(r.u32()?),
        0x40 => Op::MemGrow(r.u32()?),
        0x41 => Op::I32C(r.i32()?),
        0x42 => Op::I64C(r.i64()?),
        0x43 => Op::F32C(r.f32()?),
        0x44 => Op::F64C(r.f64()?),
        0x45..=0x4f | 0x67..=0x78 => Op::I32(op),
        0x50..=0x5a | 0x79..=0x8a => Op::I64(op),
        0x5b..=0x60 | 0x8b..=0x98 => Op::F32(op),
        0x61..=0x66 | 0x99..=0xa6 => Op::F64(op),
        0xa7..=0xc4 => Op::Cv(op),
        0xd0 => {
            r.u8()?; // heaptype (0x70 funcref)
            Op::RefNull
        }
        0xd1 => Op::RefIsNull,
        0xd2 => Op::RefFunc(r.u32()?),
        0xfc => tab(r)?,
        _ => return Err(juv_rt::terr!("wasm: opcode 0x{op:02x} not supported", "wasm : opcode 0x{op:02x} non supporté")),
    })
}

/// Clauses `try_table` : `(kind, tagidx, labelidx)` —
/// `catch_ref`/`catch_all_ref` (exnref) refusés v0.
pub fn tryt(r: &mut R) -> Result<Vec<(u8, u32, u32)>, String> {
    let mut cs = Vec::new();
    for _ in 0..r.u32()? {
        let k = r.u8()?;
        if k == 1 || k == 3 {
            return Err(juv_rt::terr!("wasm: catch_ref not supported", "wasm : catch_ref non supporté"));
        }
        let tg = if k == 0 { r.u32()? } else { 0 };
        cs.push((k, tg, r.u32()?));
    }
    Ok(cs)
}

/// `r` positioned after the `0xfc` prefix — LEB sub-opcode:
/// table.init/drop/size/grow/fill (memory `0x08..0x0b`
/// refused in v0 → Node fallback).
pub fn tab(r: &mut R) -> Result<Op, String> {
    Ok(match r.u32()? {
        s @ 0x00..=0x07 => Op::Sat(s),
        0x0c => {
            let e = r.u32()?;
            r.u8()?; // index table (0 MVP)
            Op::TabInit(e)
        }
        0x0d => Op::TabDrop(r.u32()?),
        0x0e => {
            r.u8()?; // tables dst/src (0 MVP)
            r.u8()?;
            Op::TabCopy
        }
        0x0f => {
            r.u8()?;
            Op::TabGrow
        }
        0x10 => {
            r.u8()?;
            Op::TabSize
        }
        0x11 => {
            r.u8()?;
            Op::TabFill
        }
        0x08 => Op::MemInit(r.u32()?, r.u32()?),
        0x09 => Op::DataDrop(r.u32()?),
        0x0a => Op::MemCopy(r.u32()?, r.u32()?),
        0x0b => Op::MemFill(r.u32()?),
        s => return Err(juv_rt::terr!("wasm: op 0xfc {s} not supported", "wasm : op 0xfc {s} non supporté")),
    })
}
