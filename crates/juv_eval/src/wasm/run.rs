//! Exécution Wasm maison (T2) — boucle `exec` + `Inst`/instances
//! cached per file (memory+globals+table persist between
//! calls, like Node's `Instance`); `jsworker` falls back to Node.

use super::bin::{Mod, V};
use super::dec::Op;
use super::run4::{br, Ctl};
use std::collections::BTreeMap;
use std::sync::{Mutex, OnceLock};

/// État mutable d'un module instancié.
pub struct Inst {
    /// `.wasm` file path — key of the Juv registries.
    pub path: String,
    pub m: Mod,
    /// Mémoires instanciées (multi-mémoire) — WASI/mem API = idx 0.
    pub mems: Vec<Vec<u8>>,
    pub globs: Vec<V>,
    /// Table 0 funcref — `u32::MAX` = référence nulle.
    pub tab: Vec<u32>,
    /// Live elem segments (`table.init` source) — `None` after
    /// `elem.drop`; active ones stay readable until drop.
    pub pelems: Vec<Option<Vec<u32>>>,
    /// Same for data segments (`memory.init`/`data.drop`).
    pub pdata: Vec<Option<Vec<u8>>>,
    /// `(module, name)` imports linked by `with` → `WPOOL` index.
    /// Empty outside components (imports = `host::call` host).
    pub link: super::wlink::Links,
}

pub(crate) static INSTS: OnceLock<Mutex<BTreeMap<String, Inst>>> =
    OnceLock::new();

/// Exécute `fns[fidx]` — pile de valeurs + pile de labels.
pub fn exec(st: &mut Inst, fidx: usize, args: Vec<V>, depth: u32)
    -> Result<Vec<V>, String>
{
    if depth > 512 {
        return Err(juv_rt::terr!("wasm: call depth > 512", "wasm : profondeur d'appel > 512"));
    }
    let f = &st.m.fns[fidx];
    let nres = st.m.tys[f.ty as usize].1.len();
    // ops+locals cloned: the loop mutates `st` (memory/globals).
    let ops = f.ops.clone();
    let mut loc = args;
    for &t in &f.locals {
        loc.push(match t {
            0x7f => V::I32(0),
            0x7e => V::I64(0),
            0x7d => V::F32(0.0),
            _ => V::F64(0.0),
        });
    }
    let (mut vs, mut pc) = (Vec::<V>::new(), 0usize);
    let mut ctl = vec![Ctl { lo: false, st: 0,
        end: ops.len(), res: nres, base: 0, cs: vec![] }];
    while pc < ops.len() {
        let push = |ctl: &mut Vec<Ctl>, lo, end, res, base: usize| {
            ctl.push(Ctl { lo, st: pc + 1, end, res, base, cs: vec![] });
        };
        match &ops[pc] {
            Op::Block { end, res } => push(&mut ctl, false, *end, *res, vs.len()),
            Op::Loop => push(&mut ctl, true, usize::MAX, 0, vs.len()),
            Op::If { els, end, res } => {
                let c = super::ops::pop_i32(&mut vs)?;
                push(&mut ctl, false, *end, *res, vs.len());
                pc = if c != 0 { pc + 1 } else { *els };
                continue;
            }
            Op::Else { end } => {
                pc = *end;
                continue;
            }
            Op::End => {
                ctl.pop();
            }
            Op::Unr => return Err("wasm : unreachable".into()),
            Op::Nop => {}
            Op::Br(l) => pc = br(&mut ctl, &mut vs, *l)?,
            Op::BrIf(l) => {
                if super::ops::pop_i32(&mut vs)? != 0 {
                    pc = br(&mut ctl, &mut vs, *l)?;
                    continue;
                }
            }
            Op::BrTab(ls, def) => {
                let i = super::ops::pop_i32(&mut vs)? as usize;
                pc = br(&mut ctl, &mut vs, *ls.get(i).unwrap_or(def))?;
            }
            Op::TryT { end, res, cs } => {
                push(&mut ctl, false, *end, *res, vs.len());
                ctl.last_mut().unwrap().cs = cs.clone();
            }
            Op::Throw(t) => {
                pc = super::run4::throw(st, &mut ctl, &mut vs, *t)?;
                continue;
            }
            Op::Return => break,
            Op::Call(g) | Op::CallR(g) => {
                super::call::icall(st, *g as usize, &mut vs, depth)?;
                if matches!(ops[pc], Op::CallR(_)) {
                    break;
                }
            }
            Op::CallI(ty) | Op::CallRI(ty) => {
                let i = super::ops::pop_i32(&mut vs)? as usize;
                let g = *st.tab.get(i)
                    .filter(|g| **g != u32::MAX)
                    .ok_or(juv_rt::terr!("wasm: call_indirect null/OOB", "wasm : call_indirect nul/OOB"))?;
                if st.m.fn_ty(g as usize) != *ty {
                    return Err("wasm : call_indirect signature".into());
                }
                super::call::icall(st, g as usize, &mut vs, depth)?;
                if matches!(ops[pc], Op::CallRI(_)) {
                    break;
                }
            }
            Op::TabGet | Op::TabSet | Op::TabInit(_) | Op::TabDrop(_)
            | Op::TabSize | Op::TabGrow | Op::TabFill | Op::TabCopy
            | Op::RefNull
            | Op::RefIsNull | Op::RefFunc(_) => {
                super::ops3::tab(st, &ops[pc], &mut vs)?
            }
            Op::MemInit(..) | Op::DataDrop(_) | Op::MemCopy(..)
            | Op::MemFill(_) => {
                super::ops4::bulk(st, &ops[pc], &mut vs)?
            }
            _ => super::ops::step(st, &ops[pc], &mut vs, &mut loc)?,
        }
        pc += 1;
    }
    if vs.len() < nres {
        return Err(juv_rt::terr!("wasm: short stack on return", "wasm : pile courte en retour"));
    }
    Ok(vs.split_off(vs.len() - nres))
}
