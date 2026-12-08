//! Chargement d'instance (T2) — parse + mémoire + data + args.

use super::bin::V;
use super::run::Inst;
use crate::error::EvalError;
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
    inst_mod(m, path)
}

/// `m` déjà parsé → `Inst` (partagé par `inst` fichier et `comp`
/// — modules core embarqués ; `label` = clé des globales importées).
pub fn inst_mod(m: super::bin::Mod, label: &str) -> Result<Inst, EvalError> {
    inst_link(m, label, &Default::default(), &Default::default())
}

/// `inst_mod` + liaison `with` : `links` = (md,nm)→WPOOL pour les
/// fns importées ; `gvals` = globales déjà résolues par valeur
/// (prioritaires sur le registre `GLOBALS`).
pub fn inst_link(
    m: super::bin::Mod,
    label: &str,
    links: &super::wlink::Links,
    gvals: &std::collections::BTreeMap<(String, String), V>,
) -> Result<Inst, EvalError> {
    let mut mems = Vec::with_capacity(m.mems.len());
    for &(mn, _) in &m.mems {
        if (mn as usize) << 16 > MAX_MEM {
            return Err(EvalError::new("wasm : mémoire min > 64 Mio", 0));
        }
        mems.push(vec![0u8; (mn as usize) << 16]);
    }
    let mut pdata = Vec::with_capacity(m.dsegs.len());
    for (off, seg) in &m.dsegs {
        if let Some((mi, off)) = off {
            let Some(mem) = mems.get_mut(*mi as usize) else {
                return Err(EvalError::new("wasm : data mémoire inconnue", 0));
            };
            let (o, e) = (*off as usize, *off as usize + seg.len());
            if e > mem.len() {
                return Err(EvalError::new("wasm : segment data hors mémoire", 0));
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
                return Err(EvalError::new("wasm : segment elem hors table", 0));
            }
            tab[o..e].copy_from_slice(fs);
        }
        pelems.push(Some(fs.clone()));
    }
    // Globales : importées (registre → __stack_pointer → zéro)
    // puis locales — espace index unifié.
    let mut globs: Vec<V> = Vec::new();
    let gmap = super::run3::GLOBALS
        .get_or_init(|| Mutex::new(BTreeMap::new())).lock().unwrap();
    for (md, nm, t, _mu) in &m.gimps {
        globs.push(
            gvals.get(&(md.clone(), nm.clone())).copied()
                .or_else(|| {
                    gmap.get(&(label.to_string(), nm.clone())).copied()
                })
                .unwrap_or_else(|| if nm == "__stack_pointer" {
                    V::I32(mems.first().map_or(0, |mm| mm.len()) as i32)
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
    let mut st = Inst { path: label.to_string(), globs, m, mems,
        tab, pelems, pdata, link: links.clone() };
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
