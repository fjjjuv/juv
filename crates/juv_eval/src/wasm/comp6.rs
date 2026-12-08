//! Résolution d'index spaces (scindé de `comp.rs`, règle 150) :
//! `resolve`/`resolve_core`/`inst_sort`/`inst_global_ref` +
//! `with_map` — les args `with` d'un `instantiate` deviennent les
//! liens `(md,nm)→pool` (fns) et valeurs (globales) de `inst_link`.

use super::bin::{Mod, V};
use super::comp::*;
use super::wlink::Links;
use std::collections::BTreeMap;

impl Comp {
    /// `(csort, idx)` core → `CoreFn` ; seul func (0x00) suivi.
    pub fn resolve_core(&self, cs: u8, ix: u32) -> Option<CoreFn> {
        if cs == 0x00 {
            self.core_funcs.get(ix as usize).cloned()
        } else {
            None
        }
    }
    /// `(sort, csort, idx)` espace composant → valeur résolue —
    /// sert aux `with`-args, alias d'exports et `ccall`.
    pub fn resolve(&self, so: u8, cs: u8, ix: u32) -> Option<ExVal> {
        match (so, cs) {
            (0x00, 0x00) => self.resolve_core(0x00, ix).map(ExVal::Core),
            (0x00, 0x03) => self
                .core_globs
                .get(ix as usize)
                .map(|&(p, g)| ExVal::Glob(p, g)),
            (0x01, _) => Some(ExVal::Func(ix)),
            (0x05, _) => Some(ExVal::Inst(ix)),
            _ => None,
        }
    }
    /// Référence `(pool, gidx)` d'un export global d'instance.
    pub fn inst_global_ref(&self, ii: u32, n: &str) -> Option<(u32, u32)> {
        match self.inst_sort(ii, n, 0x00, 0x03)? {
            ExVal::Glob(p, g) => Some((p, g)),
            _ => None,
        }
    }
    /// Alias/export `n` dans `cinsts[ii]` → valeur résolue.
    /// `so` = sort (0x00 core(cs) / 0x01 func / 0x05 instance).
    pub fn inst_sort(&self, ii: u32, n: &str, so: u8, cs: u8)
        -> Option<ExVal>
    {
        match self.cinsts.get(ii as usize)? {
            CInst::Real(p) => {
                let (k, g) = super::wlink::exp_of(*p, n)?;
                match (so, cs, k) {
                    (0x00, 0x00, 0) => {
                        Some(ExVal::Core((*p, n.to_string())))
                    }
                    (0x00, 0x03, 3) => Some(ExVal::Glob(*p, g)),
                    _ => None,
                }
            }
            CInst::Inline(m) => {
                let (s2, c2, ix) = *m.get(n)?;
                self.resolve(s2, c2, ix)
            }
            CInst::Nested(c) => c.exports.get(n).cloned(),
        }
    }
}

/// `with`-args `(nom, sortidx)` d'un `instantiate` composant →
/// `Prov` résolus dans les espaces **du parent** (clonables).
pub fn resolve_prov(
    c: &Comp,
    a: &BTreeMap<String, (u8, u8, u32)>,
) -> Result<BTreeMap<String, Prov>, String> {
    let mut out = BTreeMap::new();
    for (n, &(so, cs, ix)) in a {
        let i = ix as usize;
        let v = match (so, cs) {
            (0x01, _) => c
                .funcs
                .get(i)
                .cloned()
                .map(Prov::Func)
                .ok_or("with : func hors bornes")?,
            (0x05, _) => c
                .cinsts
                .get(i)
                .cloned()
                .map(Prov::Inst)
                .ok_or("with : instance hors bornes")?,
            (0x04, _) => c
                .comps
                .get(i)
                .cloned()
                .map(Prov::Comp)
                .ok_or("with : composant hors bornes")?,
            (0x03, _) => c
                .tys
                .get(i)
                .cloned()
                .map(Prov::Type)
                .ok_or("with : type hors bornes")?,
            _ => {
                return Err(format!(
                    "with «{n}» : sort {so}/{cs} non fournissable"))
            }
        };
        out.insert(n.clone(), v);
    }
    Ok(out)
}

/// Imports `(md,nm)` de `m` fournis par `a` (`with`) →
/// (liens fns → pool, globales → valeur). Un import couvert par un
/// `with` dont le fournisseur n'exporte pas ce nom → `Err` nette.
pub fn with_map(
    c: &Comp,
    m: &Mod,
    a: &[(String, u32)],
) -> Result<(Links, BTreeMap<(String, String), V>), String> {
    let (mut ln, mut gv) = (Links::new(), BTreeMap::new());
    let prov = |md: &str| {
        a.iter().find(|(n, _)| n == md).map(|(_, i)| *i)
    };
    for (md, nm, _t) in &m.fimps {
        let Some(ii) = prov(md) else { continue };
        match c.inst_sort(ii, nm, 0x00, 0x00) {
            Some(ExVal::Core((p, _))) => {
                ln.insert((md.clone(), nm.clone()), p);
            }
            _ => return Err(format!("with : « {md}.{nm} » fn non fournie")),
        }
    }
    for (md, nm, _t, _mu) in &m.gimps {
        let Some(ii) = prov(md) else { continue };
        match c.inst_global_ref(ii, nm) {
            Some((p, g)) => {
                let Some(v) = super::wlink::glob_val(p, g) else {
                    return Err("with : globale hors bornes".into());
                };
                gv.insert((md.clone(), nm.clone()), v);
            }
            _ => return Err(format!("with : « {md}.{nm} » global non fournie")),
        }
    }
    Ok((ln, gv))
}
