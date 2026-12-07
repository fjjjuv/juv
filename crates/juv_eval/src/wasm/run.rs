//! Exécution Wasm maison (T2) — `call(path, f, args)` → `Json`.
//! Instances cachées par fichier (mémoire+globales persistent entre
//! appels, comme l'`Instance` Node) ; `jsworker` retombe sur Node.

use super::bin::{Mod, V};
use super::dec::Op;
use super::run2::{br, Ctl};
use crate::error::EvalError;
use crate::json_parse::Json;
use crate::value::Value;
use std::collections::BTreeMap;
use std::sync::{Mutex, OnceLock};

/// État mutable d'un module instancié.
pub struct Inst {
    pub m: Mod,
    pub mem: Vec<u8>,
    pub globs: Vec<V>,
}

pub(crate) static INSTS: OnceLock<Mutex<BTreeMap<String, Inst>>> =
    OnceLock::new();

/// Point d'entrée : export `f` du module `path` → `Json`.
/// `wstr` : `-> str` — résultat i32 = pointeur NUL-terminé lu
/// dans la mémoire de l'instance (convention C).
pub fn call(path: &str, f: &str, a: &[Value], wstr: bool)
    -> Result<Json, EvalError>
{
    let insts = INSTS.get_or_init(|| Mutex::new(BTreeMap::new()));
    let mut map = insts.lock().unwrap();
    if !map.contains_key(path) {
        map.insert(path.to_string(), super::run2::inst(path)?);
    }
    let st = map.get_mut(path).unwrap();
    let Some(&(0, idx)) = st.m.exps.get(f) else {
        return Err(EvalError::new(format!("wasm : export « {f} » absent"), 0));
    };
    let ty = st.m.fn_ty(idx as usize);
    let (ps, _rs) = st.m.tys[ty as usize].clone();
    if ps.len() != a.len() {
        return Err(EvalError::new(
            format!("wasm : « {f} » attend {} args", ps.len()), 0));
    }
    let args = ps.iter().zip(a).map(|(t, v)| super::run2::arg_of(v, *t))
        .collect::<Result<Vec<_>, _>>().map_err(|e| EvalError::new(e, 0))?;
    let out = match st.m.local(idx as usize) {
        Some(l) => exec(st, l, args, 0),
        None => {
            let (md, nm, _) = st.m.fimps[idx as usize].clone();
            super::host::call(st, &md, &nm, &args).map(|v| vec![v])
        }
    }
    .map_err(|e| EvalError::new(e, 0))?;
    if wstr {
        let Some(V::I32(p)) = out.first() else {
            return Err(EvalError::new("wasm : -> str attend un i32 ptr", 0));
        };
        let p = *p as usize;
        if p >= st.mem.len() {
            return Err(EvalError::new("wasm : pointeur hors mémoire", 0));
        }
        let e = p + st.mem[p..].iter().position(|b| *b == 0).ok_or(
            EvalError::new("wasm : chaîne sans NUL (mémoire)", 0))?;
        return Ok(Json::Str(
            String::from_utf8_lossy(&st.mem[p..e]).into_owned()));
    }
    Ok(match out.first() {
        Some(V::I32(i)) => Json::Num(*i as f64),
        Some(V::I64(i)) => Json::Num(*i as f64),
        Some(V::F32(x)) => Json::Num(*x as f64),
        Some(V::F64(x)) => Json::Num(*x),
        None => Json::Null,
    })
}

/// Exécute `fns[fidx]` — pile de valeurs + pile de labels.
pub fn exec(st: &mut Inst, fidx: usize, args: Vec<V>, depth: u32)
    -> Result<Vec<V>, String>
{
    if depth > 512 {
        return Err("wasm : profondeur d'appel > 512".into());
    }
    let f = &st.m.fns[fidx];
    let nres = st.m.tys[f.ty as usize].1.len();
    // ops+locals clonés : la boucle mute `st` (mémoire/globales).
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
        end: ops.len(), res: nres, base: 0 }];
    while pc < ops.len() {
        let push = |ctl: &mut Vec<Ctl>, lo, end, res, base: usize| {
            ctl.push(Ctl { lo, st: pc + 1, end, res, base });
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
            Op::Return => break,
            Op::Call(g) => {
                let ty = st.m.fn_ty(*g as usize);
                let na = st.m.tys[ty as usize].0.len();
                let sub = vs.split_off(vs.len() - na);
                if let Some(l) = st.m.local(*g as usize) {
                    vs.extend(exec(st, l, sub, depth + 1)?);
                } else {
                    let (md, nm, _) = st.m.fimps[*g as usize].clone();
                    vs.push(super::host::call(st, &md, &nm, &sub)?);
                }
            }
            _ => super::ops::step(st, &ops[pc], &mut vs, &mut loc)?,
        }
        pc += 1;
    }
    Ok(vs.split_off(vs.len() - nres))
}
