//! Module Wasm décodé (T2) — `parse` produit `Mod` ; `Inst` = état
//! mutable (mémoire+globales). Fonctions importées = `fimps` (indices
//! 0..n before local `fns`) — host dispatch in `host.rs`.

use super::rd::R;
use std::collections::BTreeMap;

/// Valeur d'exécution typée.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum V {
    I32(i32), I64(i64), F32(f32), F64(f64),
}

/// 0x7f=i32 0x7e=i64 0x7d=f32 0x7c=f64 — octet brut conservé.
pub struct Fn {
    pub ty: u32,
    /// Types of additional locals (repeated by group).
    pub locals: Vec<u8>,
    /// Corps décodé en `Op` (voir dec.rs).
    pub ops: Vec<super::dec::Op>,
}

pub struct Mod {
    /// `functype` : (params, résultats) — suites d'octets type.
    pub tys: Vec<(Vec<u8>, Vec<u8>)>,
    pub fns: Vec<Fn>,
    /// nom → (kind 0=func 2=mem 3=global, index).
    pub exps: BTreeMap<String, (u8, u32)>,
    /// Mémoires (multi-mémoire) : (min, max) pages — importées
    /// then declared (index-space order).
    pub mems: Vec<(u32, Option<u32>)>,
    /// (type byte, init value) — local globals.
    pub globs: Vec<(u8, V)>,
    /// Data: `Some((memidx, off))` = active, `None` = passive.
    pub dsegs: Vec<(Option<(u32, u32)>, Vec<u8>)>,
    /// (module, name, ty) — imported fns before local `fns`.
    pub fimps: Vec<(String, String, u32)>,
    /// (module, name, ty, mut) — globals before `globs`.
    pub gimps: Vec<(String, String, u8, bool)>,
    /// Table 0 funcref : taille min/max (`u32::MAX` = réf. nulle).
    pub tab_min: u32,
    pub tab_max: Option<u32>,
    /// Elems: `Some(off)` = active, `None` = passive/declared.
    pub segs: Vec<(Option<u32>, Vec<u32>)>,
    /// `start` section: `()->()` launched at instantiation.
    pub start: Option<u32>,
    /// Tags d'exceptions (section 13) : typeidx.
    pub tags: Vec<u32>,
}

/// `type` of function `idx` (imported or local).
impl Mod {
    pub fn fn_ty(&self, idx: usize) -> u32 {
        if idx < self.fimps.len() {
            self.fimps[idx].2
        } else {
            self.fns[idx - self.fimps.len()].ty
        }
    }
/// Local `fns` index — `None` if host import.
    pub fn local(&self, idx: usize) -> Option<usize> {
        idx.checked_sub(self.fimps.len())
    }
}

fn types(r: &mut R, m: &mut Mod) -> Result<(), String> {
    for _ in 0..r.u32()? {
        if r.u8()? != 0x60 {
            return Err(juv_rt::terr!("wasm: functype expected", "wasm : functype attendu"));
        }
        let np = r.u32()? as usize;
        let ps = r.bytes(np)?.to_vec();
        let nr = r.u32()? as usize;
        m.tys.push((ps, r.bytes(nr)?.to_vec()));
    }
    Ok(())
}

fn funcs(r: &mut R, m: &mut Mod) -> Result<(), String> {
    for _ in 0..r.u32()? {
        m.fns.push(Fn { ty: r.u32()?, locals: vec![], ops: vec![] });
    }
    Ok(())
}

fn mems(r: &mut R, m: &mut Mod) -> Result<(), String> {
    for _ in 0..r.u32()? {
        m.mems.push(super::bin2::lim(r)?);
    }
    Ok(())
}

fn exports(r: &mut R, m: &mut Mod) -> Result<(), String> {
    for _ in 0..r.u32()? {
        let n = r.name()?;
        let (k, i) = (r.u8()?, r.u32()?);
        m.exps.insert(n, (k, i));
    }
    Ok(())
}

fn code(r: &mut R, m: &mut Mod) -> Result<(), String> {
    let n = r.u32()? as usize;
    for f in m.fns.iter_mut().take(n) {
        let n = r.u32()? as usize;
        let mut b = R::new(r.bytes(n)?);
        for _ in 0..b.u32()? {
            let (cnt, t) = (b.u32()?, b.u8()?);
            f.locals.extend(std::iter::repeat(t).take(cnt as usize));
        }
        f.ops = super::dec::ops(&mut b)?;
    }
    Ok(())
}

/// Octets `.wasm` → module. Magic + version vérifiés.
pub fn parse(b: &[u8]) -> Result<Mod, String> {
    if b.len() < 8 || &b[..4] != b"\0asm" || b[4..8] != [1, 0, 0, 0] {
        return Err(juv_rt::terr!("wasm: invalid magic/version", "wasm : magic/version invalide"));
    }
    let mut m = Mod { tys: vec![], fns: vec![], exps: BTreeMap::new(),
        mems: vec![], globs: vec![], dsegs: vec![],
        fimps: vec![], gimps: vec![],
        tab_min: 0, tab_max: None, segs: vec![], start: None,
        tags: vec![] };
    let mut r = R::new(&b[8..]);
    let mut seen_global = false;
    while !r.done() {
        let (id, pay) = r.section()?;
        super::bin3::tag_order(id, &mut seen_global);
        let mut s = R::new(pay);
        match id {
            1 => types(&mut s, &mut m)?,
            2 => super::bin2::imports(&mut s, &mut m)?,
            3 => funcs(&mut s, &mut m)?,
            4 => super::bin2::tables(&mut s, &mut m)?,
            5 => mems(&mut s, &mut m)?,
            6 => super::bin3::globals(&mut s, &mut m)?,
            7 => exports(&mut s, &mut m)?,
            8 => m.start = Some(s.u32()?),
            13 => super::bin3::tags(&mut s, &mut m)?,
            9 => super::bin2::elems(&mut s, &mut m)?,
            10 => code(&mut s, &mut m)?,
            11 => super::bin3::data(&mut s, &mut m)?,
            _ => {} // custom/datacount… ignorés
        }
    }
    Ok(m)
}
