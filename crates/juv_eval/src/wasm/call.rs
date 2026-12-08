//! Point d'entrée (T2) — `call(path, f, args, wstr)` → `Json` ;
//! `icall` = appel interne partagé par `call`/`call_indirect`.

use super::bin::V;
use super::run::{exec, Inst, INSTS};
use crate::error::EvalError;
use crate::json_parse::Json;
use crate::value::Value;
use std::collections::BTreeMap;
use std::sync::Mutex;

/// Point d'entrée : export `f` du module `path` → `Json`.
/// `wstr` : `-> str` — résultat i32 = pointeur NUL-terminé lu
/// dans la mémoire de l'instance (convention C).
pub fn call(path: &str, f: &str, a: &[Value], wstr: bool)
    -> Result<Json, EvalError>
{
    // En-tête `\0asm 0x0d 0x00 0x01 0x00` = binaire *composant*
    // (Component Model) — résolution via `comp2` (T2).
    if let Ok(h) = std::fs::read(path) {
        if h.len() >= 8 && h[..8] == [0x00, 0x61, 0x73, 0x6d, 0x0d, 0x00, 0x01, 0x00] {
            return super::comp2::ccall(path, f, a, wstr);
        }
    }
    let insts = INSTS.get_or_init(|| Mutex::new(BTreeMap::new()));
    let mut map = insts.lock().unwrap();
    if !map.contains_key(path) {
        map.insert(path.to_string(), super::run2::inst(path)?);
    }
    let st = map.get_mut(path).unwrap();
    call_st(st, f, a, wstr)
}

/// Corps de `call` sur une `Inst` déjà montée — partagé avec
/// `comp2` (export composant → export core de l'instance résolue).
pub fn call_st(st: &mut Inst, f: &str, a: &[Value], wstr: bool)
    -> Result<Json, EvalError>
{
    let Some(&(0, idx)) = st.m.exps.get(f) else {
        return Err(EvalError::new(format!("wasm : export « {f} » absent"), 0));
    };
    let ty = st.m.fn_ty(idx as usize);
    let (ps, rs) = st.m.tys[ty as usize].clone();
    if ps.len() != a.len() {
        return Err(EvalError::new(
            format!("wasm : « {f} » attend {} args", ps.len()), 0));
    }
    let args = ps.iter().zip(a).map(|(t, v)| super::run3::arg_of(v, *t))
        .collect::<Result<Vec<_>, _>>().map_err(|e| EvalError::new(e, 0))?;
    let out = match st.m.local(idx as usize) {
        Some(l) => exec(st, l, args, 0),
        None => {
            let (md, nm, _) = st.m.fimps[idx as usize].clone();
            let rt = rs.first().copied().unwrap_or(0);
            super::host::call(st, &md, &nm, &args, rt).map(|v| vec![v])
        }
    }
    .map_err(|e| EvalError::new(e, 0))?;
    if wstr {
        let Some(V::I32(p)) = out.first() else {
            return Err(EvalError::new("wasm : -> str attend un i32 ptr", 0));
        };
        let p = *p as usize;
        let mem = st.mems.get(0).ok_or(
            EvalError::new("wasm : mémoire absente", 0))?;
        if p >= mem.len() {
            return Err(EvalError::new("wasm : pointeur hors mémoire", 0));
        }
        let e = p + mem[p..].iter().position(|b| *b == 0).ok_or(
            EvalError::new("wasm : chaîne sans NUL (mémoire)", 0))?;
        return Ok(Json::Str(
            String::from_utf8_lossy(&mem[p..e]).into_owned()));
    }
    let one = |v: &V| match v {
        V::I32(i) => Json::Num(*i as f64),
        V::I64(i) => Json::Num(*i as f64),
        V::F32(x) => Json::Num(*x as f64),
        V::F64(x) => Json::Num(*x),
    };
    // Multi-valeurs (spec 1.1) : >1 résultat → liste — `-> any`
    // ou `-> list` la décodent en liste Juv.
    Ok(if out.len() > 1 {
        Json::Arr(out.iter().map(one).collect())
    } else {
        out.first().map(one).unwrap_or(Json::Null)
    })
}

/// Appel de `fns`/`fimps[g]` : dépile les args selon sa signature,
/// local → `exec`, import hôte → `host::call` (push si résultat).
pub fn icall(st: &mut Inst, g: usize, vs: &mut Vec<V>, depth: u32)
    -> Result<(), String>
{
    let ty = st.m.fn_ty(g);
    let (ps, rs) = st.m.tys[ty as usize].clone();
    let sub = vs.split_off(vs.len() - ps.len());
    if let Some(l) = st.m.local(g) {
        vs.extend(exec(st, l, sub, depth + 1)?);
    } else {
        let (md, nm, _) = st.m.fimps[g].clone();
        let rt = rs.first().copied().unwrap_or(0);
        let v = super::host::call(st, &md, &nm, &sub, rt)?;
        if !rs.is_empty() {
            vs.push(v);
        }
    }
    Ok(())
}
