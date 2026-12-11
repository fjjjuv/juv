//! Ops mémoire (T2) — loads/stores/sign-extends, `memory.size`
//! and `memory.grow` (ceiling = declared `max`, 1024 pages else).
//! `ma` = (memidx, offset) — multi-mémoire.

use super::bin::V;
use super::dec::{Ma, Op};
use super::ops::pop_i32;
use super::run::Inst;

/// Effective address `i32 + off` bounded to `n` bytes.
fn ea(vs: &mut Vec<V>, mem: usize, off: u32, n: usize) -> Result<usize, String> {
    let a = pop_i32(vs)? as u32 as usize + off as usize;
    if a + n > mem {
        return Err(juv_rt::terr!("wasm: memory out of bounds", "wasm : mémoire hors limites"));
    }
    Ok(a)
}

fn ld<const N: usize>(st: &mut Inst, vs: &mut Vec<V>, ma: Ma)
    -> Result<[u8; N], String>
{
    let mem = st.mems.get(ma.0 as usize)
        .ok_or(juv_rt::terr!("wasm: unknown memory", "wasm : mémoire inconnue"))?;
    let a = ea(vs, mem.len(), ma.1, N)?;
    Ok(mem[a..a + N].try_into().unwrap())
}

/// Top-of-stack int (i32/i64) truncated to `N` LE bytes.
fn int_n<const N: usize>(vs: &mut Vec<V>) -> Result<[u8; N], String> {
    let v = match vs.pop() {
        Some(V::I32(i)) => i as i64,
        Some(V::I64(i)) => i,
        _ => return Err(juv_rt::terr!("wasm: integer expected", "wasm : entier attendu")),
    };
    Ok(v.to_le_bytes()[..N].try_into().unwrap())
}

fn sto<const N: usize>(st: &mut Inst, vs: &mut Vec<V>, ma: Ma, b: [u8; N])
    -> Result<(), String>
{
    let mem = st.mems.get_mut(ma.0 as usize)
        .ok_or(juv_rt::terr!("wasm: unknown memory", "wasm : mémoire inconnue"))?;
    let a = ea(vs, mem.len(), ma.1, N)?;
    mem[a..a + N].copy_from_slice(&b);
    Ok(())
}

/// Loads: `V` built from `N` little-endian bytes.
fn load(st: &mut Inst, vs: &mut Vec<V>, op: &Op) -> Result<bool, String> {
    let v = match op {
        Op::I32Load(m) => V::I32(i32::from_le_bytes(ld::<4>(st, vs, *m)?)),
        Op::I64Load(m) => V::I64(i64::from_le_bytes(ld::<8>(st, vs, *m)?)),
        Op::F32Load(m) => V::F32(f32::from_le_bytes(ld::<4>(st, vs, *m)?)),
        Op::F64Load(m) => V::F64(f64::from_le_bytes(ld::<8>(st, vs, *m)?)),
        Op::I32Load8s(m) => V::I32(ld::<1>(st, vs, *m)?[0] as i8 as i32),
        Op::I32Load8u(m) => V::I32(ld::<1>(st, vs, *m)?[0] as i32),
        Op::I32Load16s(m) => V::I32(i16::from_le_bytes(ld::<2>(st, vs, *m)?) as i32),
        Op::I32Load16u(m) => V::I32(u16::from_le_bytes(ld::<2>(st, vs, *m)?) as i32),
        Op::I64Load8s(m) => V::I64(ld::<1>(st, vs, *m)?[0] as i8 as i64),
        Op::I64Load8u(m) => V::I64(ld::<1>(st, vs, *m)?[0] as i64),
        Op::I64Load16s(m) => V::I64(i16::from_le_bytes(ld::<2>(st, vs, *m)?) as i64),
        Op::I64Load16u(m) => V::I64(u16::from_le_bytes(ld::<2>(st, vs, *m)?) as i64),
        Op::I64Load32s(m) => V::I64(i32::from_le_bytes(ld::<4>(st, vs, *m)?) as i64),
        Op::I64Load32u(m) => V::I64(u32::from_le_bytes(ld::<4>(st, vs, *m)?) as i64),
        _ => return Ok(false),
    };
    vs.push(v);
    Ok(true)
}

/// Stores + size/grow — `Ok(false)` if the op isn't memory.
pub fn mem(st: &mut Inst, op: &Op, vs: &mut Vec<V>) -> Result<(), String> {
    if load(st, vs, op)? {
        return Ok(());
    }
    match op {
        Op::I32Store(m) => {
            let V::I32(v) = vs.pop().ok_or(juv_rt::terr!("wasm: i32 expected", "wasm : i32 attendu"))? else {
                return Err(juv_rt::terr!("wasm: i32 expected", "wasm : i32 attendu"));
            };
            sto::<4>(st, vs, *m, v.to_le_bytes())?;
        }
        Op::I64Store(m) => {
            let V::I64(v) = vs.pop().ok_or(juv_rt::terr!("wasm: i64 expected", "wasm : i64 attendu"))? else {
                return Err(juv_rt::terr!("wasm: i64 expected", "wasm : i64 attendu"));
            };
            sto::<8>(st, vs, *m, v.to_le_bytes())?;
        }
        Op::F32Store(m) => {
            let V::F32(v) = vs.pop().ok_or(juv_rt::terr!("wasm: f32 expected", "wasm : f32 attendu"))? else {
                return Err(juv_rt::terr!("wasm: f32 expected", "wasm : f32 attendu"));
            };
            sto::<4>(st, vs, *m, v.to_le_bytes())?;
        }
        Op::F64Store(m) => {
            let V::F64(v) = vs.pop().ok_or(juv_rt::terr!("wasm: f64 expected", "wasm : f64 attendu"))? else {
                return Err(juv_rt::terr!("wasm: f64 expected", "wasm : f64 attendu"));
            };
            sto::<8>(st, vs, *m, v.to_le_bytes())?;
        }
        Op::I32Store8(m) | Op::I64Store8(m) => {
            let b = int_n::<1>(vs)?;
            sto::<1>(st, vs, *m, b)?;
        }
        Op::I32Store16(m) | Op::I64Store16(m) => {
            let b = int_n::<2>(vs)?;
            sto::<2>(st, vs, *m, b)?;
        }
        Op::I64Store32(m) => {
            let b = int_n::<4>(vs)?;
            sto::<4>(st, vs, *m, b)?;
        }
        Op::MemSize(m) => vs.push(V::I32((st.mems.get(*m as usize)
            .ok_or(juv_rt::terr!("wasm: unknown memory", "wasm : mémoire inconnue"))?.len() >> 16) as i32)),
        Op::MemGrow(m) => {
            let d = pop_i32(vs)? as u32 as usize;
            let max = st.m.mems.get(*m as usize)
                .and_then(|mm| mm.1).unwrap_or(1024).min(1024) as usize;
            let mem = st.mems.get_mut(*m as usize)
                .ok_or(juv_rt::terr!("wasm: unknown memory", "wasm : mémoire inconnue"))?;
            let old = mem.len() >> 16;
            if old + d > max {
                vs.push(V::I32(-1));
            } else {
                mem.resize(mem.len() + (d << 16), 0);
                vs.push(V::I32(old as i32));
            }
        }
        _ => return Err("wasm : op inattendu".into()),
    }
    Ok(())
}
