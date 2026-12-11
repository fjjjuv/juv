//! Ops table/réfs (T2) — `table.get/set/init/size/grow/fill`,
//! `elem.drop`, `ref.null/is_null/func`. Convention : funcref =
//! `V::I32(function index)`, null ref = `I32(-1)`
//! (stored `u32::MAX` in `tab`).

use super::bin::V;
use super::dec::Op;
use super::ops::pop_i32;
use super::run::Inst;

fn rf(v: i32) -> V {
    V::I32(v)
}

/// Executes a table/ref op — `op` is one of the variants
/// `Tab*`/`Ref*`.
pub fn tab(st: &mut Inst, op: &Op, vs: &mut Vec<V>)
    -> Result<(), String>
{
    match op {
        Op::TabGet => {
            let i = pop_i32(vs)? as usize;
            let v = *st.tab.get(i)
                .ok_or(juv_rt::terr!("wasm: table.get out of bounds", "wasm : table.get hors limites"))?;
            vs.push(rf(v as i32));
        }
        Op::TabSet => {
            let v = pop_i32(vs)?;
            let i = pop_i32(vs)? as usize;
            *st.tab.get_mut(i)
                .ok_or(juv_rt::terr!("wasm: table.set out of bounds", "wasm : table.set hors limites"))? = v as u32;
        }
        Op::TabInit(e) => {
            let n = pop_i32(vs)? as usize;
            let s = pop_i32(vs)? as usize;
            let d = pop_i32(vs)? as usize;
            let seg = st.pelems.get(*e as usize)
                .and_then(|p| p.as_ref())
                .ok_or(juv_rt::terr!("wasm: elem segment dropped/invalid", "wasm : elem segment libéré/invalide"))?;
            if s.checked_add(n).is_none_or(|e| e > seg.len())
                || d.checked_add(n).is_none_or(|e| e > st.tab.len())
            {
                return Err(juv_rt::terr!("wasm: table.init out of bounds", "wasm : table.init hors limites"));
            }
            st.tab[d..d + n].copy_from_slice(&seg[s..s + n]);
        }
        Op::TabDrop(e) => {
            *st.pelems.get_mut(*e as usize)
                .ok_or(juv_rt::terr!("wasm: invalid elem.drop index", "wasm : elem.drop index invalide"))? = None;
        }
        Op::TabSize => vs.push(rf(st.tab.len() as i32)),
        Op::TabGrow => {
            let v = pop_i32(vs)?;
            let n = pop_i32(vs)? as usize;
            let old = st.tab.len();
            let ok = n.checked_add(old).is_some_and(|e| {
                st.m.tab_max.is_none_or(|mx| e <= mx as usize)
            });
            if ok {
                st.tab.resize(old + n, v as u32);
            }
            vs.push(rf(if ok { old as i32 } else { -1 }));
        }
        Op::TabFill => {
            let n = pop_i32(vs)? as usize;
            let v = pop_i32(vs)?;
            let i = pop_i32(vs)? as usize;
            if i.checked_add(n).is_none_or(|e| e > st.tab.len()) {
                return Err(juv_rt::terr!("wasm: table.fill out of bounds", "wasm : table.fill hors limites"));
            }
            st.tab[i..i + n].fill(v as u32);
        }
        Op::TabCopy => {
            let n = pop_i32(vs)? as usize;
            let s = pop_i32(vs)? as usize;
            let d = pop_i32(vs)? as usize;
            if s.checked_add(n).is_none_or(|e| e > st.tab.len())
                || d.checked_add(n).is_none_or(|e| e > st.tab.len())
            {
                return Err(juv_rt::terr!("wasm: table.copy out of bounds", "wasm : table.copy hors limites"));
            }
            st.tab.copy_within(s..s + n, d);
        }
        Op::RefNull => vs.push(rf(-1)),
        Op::RefIsNull => {
            let v = vs.pop().ok_or(juv_rt::terr!("wasm: empty stack", "wasm : pile vide"))?;
            vs.push(rf(matches!(v, V::I32(-1)) as i32));
        }
        Op::RefFunc(f) => vs.push(rf(*f as i32)),
        _ => unreachable!(),
    }
    Ok(())
}
