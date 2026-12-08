//! ABI canonique exécutée (`canon lift`) — `call_func` :
//! params Juv → `lower` (scalaires directs ; `string` utf8 écrite
//! via `realloc` dans la mémoire `opts.memory` → `(i32,i32)`) ;
//! résultat → `lift` (scalaire direct ; `string`/`list` → flat>1
//! donc retptr i32 → `(ptr,len)` lus en mémoire) ; `post-return`
//! appelé avec les résultats bruts. Composite (record, list…) →
//! `Err` honnête — jamais de valeur adaptée à moitié.

use super::bin::V;
use super::comp::*;
use super::wlink;
use crate::json_parse::Json;
use crate::value::Value;

/// `funcs[fi]` appelée avec `a` args Juv → `Json`.
pub fn call_func(c: &Comp, fi: u32, a: &[Value]) -> Result<Json, String> {
    let Some(CFunc::Lift { cf, o, ps, rs }) = c.funcs.get(fi as usize)
    else {
        return Err("composant : func hôte non appelable".into());
    };
    if ps.len() != a.len() {
        return Err(format!(
            "composant : func attend {} args (reçu {})",
            ps.len(),
            a.len()
        ));
    }
    if o.enc != 0 {
        return Err("canon : string-encoding ≠ utf8".into());
    }
    let rc = wlink::get(cf.0).ok_or("composant : instance morte")?;
    let mut st = rc
        .try_lock()
        .map_err(|_| "composant : réentrance inter-instances")?;
    let mut vs = Vec::new();
    for (ct, v) in ps.iter().zip(a.iter()) {
        lower(&mut st, cf.0, *ct, v, o, &mut vs)?;
    }
    if vs.len() > 16 {
        return Err("canon : params aplatis > 16 (mémoire)".into());
    }
    let out = wlink::call_named(&mut st, &cf.1, vs, 0)?;
    let j = super::comp10::lift(&mut st, *rs, &out, o)?;
    if let Some((pi, pn)) = &o.post {
        let raw = out.clone();
        if *pi == cf.0 {
            let _ = wlink::call_named(&mut st, pn, raw, 0)?;
        } else {
            let _ = wlink::call_export(*pi, pn, raw, 1)?;
        }
    }
    Ok(j)
}

/// `Value` Juv → valeurs core aplaties (push dans `vs`).
/// `string` : `realloc(0,0,1,len)` → ptr, octets utf8 → `(ptr,len)`.
fn lower(
    st: &mut super::run::Inst,
    selfpool: u32,
    ct: CT,
    v: &Value,
    o: &CanonOpts,
    vs: &mut Vec<V>,
) -> Result<(), String> {
    let num = |v: &Value| match v {
        Value::Int(i) => Some(*i),
        Value::Float(f) => Some(*f as i64),
        _ => None,
    };
    match ct {
        CT::Bool => vs.push(V::I32(num(v).unwrap_or(0) as i32 & 1)),
        CT::S(64) => vs.push(V::I64(num(v).unwrap_or(0))),
        CT::S(8) => vs.push(V::I32(num(v).unwrap_or(0) as i8 as i32)),
        CT::S(16) => vs.push(V::I32(num(v).unwrap_or(0) as i16 as i32)),
        CT::S(_) => vs.push(V::I32(num(v).unwrap_or(0) as i32)),
        CT::U(64) => vs.push(V::I64(num(v).unwrap_or(0))),
        CT::U(_) => vs.push(V::I32(num(v).unwrap_or(0) as u32 as i32)),
        CT::F(w) => {
            let f = match v {
                Value::Float(f) => *f,
                Value::Int(i) => *i as f64,
                _ => 0.0,
            };
            vs.push(if w == 32 { V::F32(f as f32) } else { V::F64(f) });
        }
        CT::Char => {
            let cp = match v {
                Value::Str(s) => s.chars().next().unwrap_or('\0') as u32,
                _ => num(v).unwrap_or(0) as u32,
            };
            vs.push(V::I32(cp as i32));
        }
        CT::Str => lower_str(st, selfpool, v, o, vs)?,
        CT::Ty(_) => {
            return Err("canon : composite (list/record…) hors v0".into())
        }
    }
    Ok(())
}

/// `string` utf8 : realloc(alloue) → écriture dans `mems[mem]` →
/// `(ptr, len)` aplatis. `realloc`/`memory` requis par l'ABI.
fn lower_str(
    st: &mut super::run::Inst,
    selfpool: u32,
    v: &Value,
    o: &CanonOpts,
    vs: &mut Vec<V>,
) -> Result<(), String> {
    let mi = o.mem.ok_or("canon : string sans (memory)")? as usize;
    let (rp, rn) = o
        .realloc
        .clone()
        .ok_or("canon : string sans (realloc)")?;
    if rp != selfpool {
        return Err("canon : realloc hors instance (cross)".into());
    }
    let s = match v {
        Value::Str(s) => s.to_string(),
        Value::Int(i) => i.to_string(),
        Value::Float(f) => f.to_string(),
        _ => String::new(),
    };
    let b = s.as_bytes();
    let args = vec![
        V::I32(0),
        V::I32(0),
        V::I32(1), // align
        V::I32(b.len() as i32),
    ];
    let out = wlink::call_named(st, &rn, args, 0)?;
    let Some(&V::I32(ptr)) = out.first() else {
        return Err("canon : realloc sans retour i32".into());
    };
    let mem = st.mems.get_mut(mi).ok_or("canon : mémoire absente")?;
    let (p, e) = (ptr as usize, ptr as usize + b.len());
    if e > mem.len() {
        return Err("canon : realloc hors mémoire".into());
    }
    mem[p..e].copy_from_slice(b);
    vs.push(V::I32(ptr));
    vs.push(V::I32(b.len() as i32));
    Ok(())
}
