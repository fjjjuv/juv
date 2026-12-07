//! Chargement d'instance (T2) — parse + mémoire + data + args.

use super::bin::V;
use super::run::Inst;
use crate::error::EvalError;
use crate::value::Value;

/// Page Wasm = 64 Kio ; plafond mémoire v0 = 64 Mio (anti-bombe).
const MAX_MEM: usize = 64 << 20;

/// `path` → `Inst` : module parsé, mémoire dimensionnée, segments
/// data actifs appliqués, globales initiales copiées.
pub fn inst(path: &str) -> Result<Inst, EvalError> {
    let b = std::fs::read(path)
        .map_err(|_| EvalError::new(format!("wasm : « {path} » illisible"), 0))?;
    let m = super::bin::parse(&b).map_err(|e| EvalError::new(e, 0))?;
    if (m.mem_min as usize) << 16 > MAX_MEM {
        return Err(EvalError::new("wasm : mémoire min > 64 Mio", 0));
    }
    let mut mem = vec![0u8; (m.mem_min as usize) << 16];
    for (off, seg) in &m.data {
        let (o, e) = (*off as usize, *off as usize + seg.len());
        if e > mem.len() {
            return Err(EvalError::new("wasm : segment data hors mémoire", 0));
        }
        mem[o..e].copy_from_slice(seg);
    }
    Ok(Inst { globs: m.globs.iter().map(|g| g.1).collect(), m, mem })
}

/// Label de contrôle : br → `end` (bloc/if) ou `st` (loop).
pub struct Ctl {
    pub lo: bool,
    pub st: usize,
    pub end: usize,
    pub res: usize,
    pub base: usize,
}

/// `br l` : dépile l(+1 pour bloc) labels, saute à la cible.
pub fn br(ctl: &mut Vec<Ctl>, vs: &mut Vec<V>, l: u32) -> Result<usize, String> {
    let n = ctl.len();
    if l as usize >= n {
        return Err("wasm : br hors labels".into());
    }
    let (lo, st, end, res, keep) = {
        let c = &ctl[n - 1 - l as usize];
        (c.lo, c.st, c.end, c.res, c.base)
    };
    let take = if lo { 0 } else { res };
    let tail: Vec<V> = vs[vs.len() - take..].to_vec();
    vs.truncate(keep);
    vs.extend(tail);
    if lo {
        ctl.truncate(n - l as usize);
        Ok(st)
    } else {
        ctl.truncate(n - 1 - l as usize);
        Ok(end)
    }
}

/// `Value` Juv → `V` wasm selon le type param attendu.
pub fn arg_of(v: &Value, t: u8) -> Result<V, String> {
    Ok(match (t, v) {
        (0x7f, Value::Int(i)) => V::I32(*i as i32),
        (0x7f, Value::Float(f)) => V::I32(*f as i32),
        (0x7f, Value::Bool(b)) => V::I32(*b as i32),
        (0x7e, Value::Int(i)) => V::I64(*i),
        (0x7e, Value::Float(f)) => V::I64(*f as i64),
        (0x7d, Value::Float(f)) => V::F32(*f as f32),
        (0x7d, Value::Int(i)) => V::F32(*i as f32),
        (0x7c, Value::Float(f)) => V::F64(*f),
        (0x7c, Value::Int(i)) => V::F64(*i as f64),
        _ => return Err("wasm : arg non numérique".into()),
    })
}
