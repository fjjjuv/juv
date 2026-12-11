//! No non-control execution (T2) — locals/globals/consts/
//! drop. Mémoire = `ops2.rs`, numérique = `num.rs`.

use super::bin::V;
use super::dec::Op;
use super::run::Inst;

pub fn pop_i32(vs: &mut Vec<V>) -> Result<i32, String> {
    match vs.pop() {
        Some(V::I32(i)) => Ok(i),
        _ => Err(juv_rt::terr!("wasm: i32 expected", "wasm : i32 attendu")),
    }
}

/// Non-control-flow `Op` → mutates stacks/memory.
pub fn step(st: &mut Inst, op: &Op, vs: &mut Vec<V>, loc: &mut Vec<V>)
    -> Result<(), String>
{
    match op {
        Op::LGet(i) => vs.push(loc[*i as usize]),
        Op::LSet(i) => loc[*i as usize] = vs.pop().ok_or(juv_rt::terr!("wasm: empty stack", "wasm : pile vide"))?,
        Op::LTee(i) => loc[*i as usize] = *vs.last().ok_or(juv_rt::terr!("wasm: empty stack", "wasm : pile vide"))?,
        Op::GGet(i) => vs.push(st.globs[*i as usize]),
        Op::GSet(i) => st.globs[*i as usize] = vs.pop().ok_or(juv_rt::terr!("wasm: empty stack", "wasm : pile vide"))?,
        Op::I32C(v) => vs.push(V::I32(*v)),
        Op::I64C(v) => vs.push(V::I64(*v)),
        Op::F32C(v) => vs.push(V::F32(*v)),
        Op::F64C(v) => vs.push(V::F64(*v)),
        Op::Drop => {
            vs.pop();
        }
        Op::Sel => {
            let c = pop_i32(vs)?;
            let b = vs.pop().ok_or(juv_rt::terr!("wasm: empty stack", "wasm : pile vide"))?;
            let a = vs.pop().ok_or(juv_rt::terr!("wasm: empty stack", "wasm : pile vide"))?;
            vs.push(if c != 0 { a } else { b });
        }
        Op::I32(_) | Op::I64(_) | Op::F32(_) | Op::F64(_) => {
            super::num::num(op, vs)?
        }
        Op::Cv(c) => super::num2::cv(*c, vs)?,
        Op::Sat(s) => super::num3::sat(*s, vs)?,
        _ => super::ops2::mem(st, op, vs)?,
    }
    Ok(())
}
