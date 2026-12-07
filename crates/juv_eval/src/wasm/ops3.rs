//! Ops table/réfs (T2) — `table.get/set/init/size/grow/fill`,
//! `elem.drop`, `ref.null/is_null/func`. Convention : funcref =
//! `V::I32(index fonction)`, référence nulle = `I32(-1)`
//! (stocké `u32::MAX` dans `tab`).

use super::bin::V;
use super::dec::Op;
use super::ops::pop_i32;
use super::run::Inst;

fn rf(v: i32) -> V {
    V::I32(v)
}

/// Exécute un op table/réf — `op` est l'une des variantes
/// `Tab*`/`Ref*`.
pub fn tab(st: &mut Inst, op: &Op, vs: &mut Vec<V>)
    -> Result<(), String>
{
    match op {
        Op::TabGet => {
            let i = pop_i32(vs)? as usize;
            let v = *st.tab.get(i)
                .ok_or("wasm : table.get hors limites")?;
            vs.push(rf(v as i32));
        }
        Op::TabSet => {
            let v = pop_i32(vs)?;
            let i = pop_i32(vs)? as usize;
            *st.tab.get_mut(i)
                .ok_or("wasm : table.set hors limites")? = v as u32;
        }
        Op::TabInit(e) => {
            let n = pop_i32(vs)? as usize;
            let s = pop_i32(vs)? as usize;
            let d = pop_i32(vs)? as usize;
            let seg = st.pelems.get(*e as usize)
                .and_then(|p| p.as_ref())
                .ok_or("wasm : elem segment libéré/invalide")?;
            if s.checked_add(n).is_none_or(|e| e > seg.len())
                || d.checked_add(n).is_none_or(|e| e > st.tab.len())
            {
                return Err("wasm : table.init hors limites".into());
            }
            st.tab[d..d + n].copy_from_slice(&seg[s..s + n]);
        }
        Op::TabDrop(e) => {
            *st.pelems.get_mut(*e as usize)
                .ok_or("wasm : elem.drop index invalide")? = None;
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
                return Err("wasm : table.fill hors limites".into());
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
                return Err("wasm : table.copy hors limites".into());
            }
            st.tab.copy_within(s..s + n, d);
        }
        Op::RefNull => vs.push(rf(-1)),
        Op::RefIsNull => {
            let v = vs.pop().ok_or("wasm : pile vide")?;
            vs.push(rf(matches!(v, V::I32(-1)) as i32));
        }
        Op::RefFunc(f) => vs.push(rf(*f as i32)),
        Op::MemInit(e) => {
            let n = pop_i32(vs)? as usize;
            let s = pop_i32(vs)? as usize;
            let d = pop_i32(vs)? as usize;
            let seg = st.pdata.get(*e as usize)
                .and_then(|p| p.as_ref())
                .ok_or("wasm : data segment libéré/invalide")?;
            if s.checked_add(n).is_none_or(|e| e > seg.len())
                || d.checked_add(n).is_none_or(|e| e > st.mem.len())
            {
                return Err("wasm : memory.init hors limites".into());
            }
            st.mem[d..d + n].copy_from_slice(&seg[s..s + n]);
        }
        Op::DataDrop(e) => {
            *st.pdata.get_mut(*e as usize)
                .ok_or("wasm : data.drop index invalide")? = None;
        }
        Op::MemCopy => {
            let n = pop_i32(vs)? as usize;
            let s = pop_i32(vs)? as usize;
            let d = pop_i32(vs)? as usize;
            if s.checked_add(n).is_none_or(|e| e > st.mem.len())
                || d.checked_add(n).is_none_or(|e| e > st.mem.len())
            {
                return Err("wasm : memory.copy hors limites".into());
            }
            st.mem.copy_within(s..s + n, d);
        }
        Op::MemFill => {
            let n = pop_i32(vs)? as usize;
            let v = pop_i32(vs)? as u8;
            let d = pop_i32(vs)? as usize;
            if d.checked_add(n).is_none_or(|e| e > st.mem.len()) {
                return Err("wasm : memory.fill hors limites".into());
            }
            st.mem[d..d + n].fill(v);
        }
        _ => unreachable!(),
    }
    Ok(())
}
