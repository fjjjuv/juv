//! Chargement d'instance (T2) — parse + mémoire + data + args.

use super::bin::V;
use super::run::Inst;
use crate::error::EvalError;
use crate::value::Value;
use std::collections::BTreeMap;
use std::sync::Mutex;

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
    let mut pdata = Vec::with_capacity(m.dsegs.len());
    for (off, seg) in &m.dsegs {
        if let Some(off) = off {
            let (o, e) = (*off as usize, *off as usize + seg.len());
            if e > mem.len() {
                return Err(EvalError::new(
                    "wasm : segment data hors mémoire", 0));
            }
            mem[o..e].copy_from_slice(seg);
        }
        pdata.push(Some(seg.clone()));
    }
    let mut tab = vec![u32::MAX; m.tab_min as usize];
    let mut pelems = Vec::with_capacity(m.segs.len());
    for (off, fs) in &m.segs {
        if let Some(off) = off {
            let (o, e) = (*off as usize, *off as usize + fs.len());
            if e > tab.len() {
                return Err(EvalError::new(
                    "wasm : segment elem hors table", 0));
            }
            tab[o..e].copy_from_slice(fs);
        }
        pelems.push(Some(fs.clone()));
    }
    // Globales : importées (registre → __stack_pointer → zéro)
    // puis locales — espace index unifié.
    let mut globs: Vec<V> = Vec::new();
    let gmap = super::run3::GLOBALS
        .get_or_init(|| Mutex::new(BTreeMap::new()))
        .lock().unwrap();
    for (_md, nm, t, _mu) in &m.gimps {
        globs.push(
            gmap.get(&(path.to_string(), nm.clone())).copied()
                .unwrap_or_else(|| if nm == "__stack_pointer" {
                    V::I32(mem.len() as i32)
                } else {
                    match t {
                        0x7f => V::I32(0),
                        0x7e => V::I64(0),
                        0x7d => V::F32(0.0),
                        _ => V::F64(0.0),
                    }
                }));

    }
    drop(gmap);
    globs.extend(m.globs.iter().map(|g| g.1));
    let mut st = Inst { path: path.to_string(), globs, m, mem,
        tab, pelems, pdata };
    // Section `start` : `()->()` lancée après init (mémoire,
    // tables, globales prêtes — comme `Instance` Node).
    if let Some(s) = st.m.start {
        let Some(l) = st.m.local(s as usize) else {
            return Err(EvalError::new("wasm : start importé", 0));
        };
        super::run::exec(&mut st, l, vec![], 0)
            .map_err(|e| EvalError::new(e, 0))?;
    }
    Ok(st)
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
