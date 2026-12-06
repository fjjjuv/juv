//! Ops mémoire (T2) — loads/stores 0x28..=0x3e. `memarg` =
//! `align offset` — align ignoré (le host tolère le non-aligné).

use super::dec::Op;
use super::rd::R;

fn memarg(r: &mut R) -> Result<u32, String> {
    r.u32()?; // align
    r.u32()
}

/// `r` positionné après l'opcode `op` (0x28..=0x3e).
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
