//! Ops bulk-mémoire (T2) — `memory.init`/`data.drop`/`memory.copy`
//! (y compris inter-mémoires) /`memory.fill` — memidx explicite.

use super::bin::V;
use super::dec::Op;
use super::ops::pop_i32;
use super::run::Inst;

/// `mems[i]` or error.
fn mat(mems: &mut [Vec<u8>], i: u32) -> Result<&mut Vec<u8>, String> {
    mems.get_mut(i as usize).ok_or(juv_rt::terr!("wasm: unknown memory", "wasm : mémoire inconnue"))
}

/// Executes a bulk-memory op — `op` is `MemInit`/`DataDrop`/
/// `MemCopy`/`MemFill`.
pub fn bulk(st: &mut Inst, op: &Op, vs: &mut Vec<V>)
    -> Result<(), String>
{
    match op {
        Op::MemInit(e, mi) => {
            let n = pop_i32(vs)? as usize;
            let s = pop_i32(vs)? as usize;
            let d = pop_i32(vs)? as usize;
            let seg = st.pdata.get(*e as usize)
                .and_then(|p| p.as_ref())
                .ok_or(juv_rt::terr!("wasm: data segment dropped/invalid", "wasm : data segment libéré/invalide"))?;
            if s.checked_add(n).is_none_or(|e| e > seg.len()) {
                return Err(juv_rt::terr!("wasm: memory.init out of bounds", "wasm : memory.init hors limites"));
            }
            let mem = mat(&mut st.mems, *mi)?;
            if d.checked_add(n).is_none_or(|e| e > mem.len()) {
                return Err(juv_rt::terr!("wasm: memory.init out of bounds", "wasm : memory.init hors limites"));
            }
            mem[d..d + n].copy_from_slice(&seg[s..s + n]);
        }
        Op::DataDrop(e) => {
            *st.pdata.get_mut(*e as usize)
                .ok_or(juv_rt::terr!("wasm: invalid data.drop index", "wasm : data.drop index invalide"))? = None;
        }
        Op::MemCopy(dm, sm) => {
            let n = pop_i32(vs)? as usize;
            let s = pop_i32(vs)? as usize;
            let d = pop_i32(vs)? as usize;
            let (dm, sm) = (*dm, *sm);
            if dm == sm {
                let mem = mat(&mut st.mems, dm)?;
                if s.checked_add(n).is_none_or(|e| e > mem.len())
                    || d.checked_add(n).is_none_or(|e| e > mem.len())
                {
                    return Err(juv_rt::terr!("wasm: memory.copy out of bounds", "wasm : memory.copy hors limites"));
                }
                mem.copy_within(s..s + n, d);
            } else {
                let src = st.mems.get(sm as usize)
                    .ok_or(juv_rt::terr!("wasm: unknown memory", "wasm : mémoire inconnue"))?;
                if s.checked_add(n).is_none_or(|e| e > src.len()) {
                    return Err(juv_rt::terr!("wasm: memory.copy out of bounds", "wasm : memory.copy hors limites"));
                }
                let tmp = src[s..s + n].to_vec();
                let dst = mat(&mut st.mems, dm)?;
                if d.checked_add(n).is_none_or(|e| e > dst.len()) {
                    return Err(juv_rt::terr!("wasm: memory.copy out of bounds", "wasm : memory.copy hors limites"));
                }
                dst[d..d + n].copy_from_slice(&tmp);
            }
        }
        Op::MemFill(mi) => {
            let n = pop_i32(vs)? as usize;
            let v = pop_i32(vs)? as u8;
            let d = pop_i32(vs)? as usize;
            let mem = mat(&mut st.mems, *mi)?;
            if d.checked_add(n).is_none_or(|e| e > mem.len()) {
                return Err(juv_rt::terr!("wasm: memory.fill out of bounds", "wasm : memory.fill hors limites"));
            }
            mem[d..d + n].fill(v);
        }
        _ => unreachable!(),
    }
    Ok(())
}
