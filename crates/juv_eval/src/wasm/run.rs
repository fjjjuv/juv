//! Exécution Wasm maison (T2) — `call(path, f, args)` → `Json`.
//! Instances cachées par fichier (mémoire+globales persistent entre
//! appels, comme l'`Instance` Node) ; `jsworker` retombe sur Node.

use super::bin::{Mod, V};
use super::dec::Op;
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

static INSTS: OnceLock<Mutex<BTreeMap<String, Inst>>> = OnceLock::new();

/// Point d'entrée : export `f` du module `path` → `Json`.
pub fn call(path: &str, f: &str, a: &[Value]) -> Result<Json, EvalError> {
    let insts = INSTS.get_or_init(|| Mutex::new(BTreeMap::new()));
    let mut map = insts.lock().unwrap();
    if !map.contains_key(path) {
        map.insert(path.to_string(), super::run2::inst(path)?);
    }
    let st = map.get_mut(path).unwrap();
    let Some(&(0, idx)) = st.m.exps.get(f) else {
        return Err(EvalError::new(format!("wasm : export « {f} » absent"), 0));
    };
    let ty = &st.m.fns[idx as usize].ty;
    let (ps, _rs) = st.m.tys[*ty as usize].clone();
    if ps.len() != a.len() {
        return Err(EvalError::new(
            format!("wasm : « {f} » attend {} args", ps.len()), 0));
    }
    let args = ps.iter().zip(a).map(|(t, v)| super::run2::arg_of(v, *t))
        .collect::<Result<Vec<_>, _>>().map_err(|e| EvalError::new(e, 0))?;
    let out = exec(st, idx as usize, args, 0).map_err(|e| EvalError::new(e, 0))?;
    Ok(match out.first() {
        Some(V::I32(i)) => Json::Num(*i as f64),
        Some(V::I64(i)) => Json::Num(*i as f64),
        Some(V::F32(x)) => Json::Num(*x as f64),
        Some(V::F64(x)) => Json::Num(*x),
        None => Json::Null,
    })
}

/// Label de contrôle : br → `end` (bloc/if) ou `start` (loop).
struct Ctl {
    lo: bool,
    start: usize,
    end: usize,
    res: usize,
    base: usize,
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
    let mut ctl = vec![Ctl { lo: false, start: 0,
        end: ops.len(), res: nres, base: 0 }];
    while pc < ops.len() {
        let push = |ctl: &mut Vec<Ctl>, lo, end, res, base: usize| {
            ctl.push(Ctl { lo, start: pc + 1, end, res, base });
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
                let na = st.m.tys[st.m.fns[*g as usize].ty as usize].0.len();
                let sub = vs.split_off(vs.len() - na);
                vs.extend(exec(st, *g as usize, sub, depth + 1)?);
            }
            _ => super::ops::step(st, &ops[pc], &mut vs, &mut loc)?,
        }
        pc += 1;
    }
    Ok(vs.split_off(vs.len() - nres))
}

/// `br l` : dépile l(+1 pour bloc) labels, saute à la cible.
fn br(ctl: &mut Vec<Ctl>, vs: &mut Vec<V>, l: u32) -> Result<usize, String> {
    let n = ctl.len();
    if l as usize >= n {
        return Err("wasm : br hors labels".into());
    }
    let (lo, start, end, res, keep) = {
        let c = &ctl[n - 1 - l as usize];
        (c.lo, c.start, c.end, c.res, c.base)
    };
    let take = if lo { 0 } else { res };
    let tail: Vec<V> = vs[vs.len() - take..].to_vec();
    vs.truncate(keep);
    vs.extend(tail);
    if lo {
        ctl.truncate(n - l as usize);
        Ok(start)
    } else {
        ctl.truncate(n - 1 - l as usize);
        Ok(end)
    }
}
