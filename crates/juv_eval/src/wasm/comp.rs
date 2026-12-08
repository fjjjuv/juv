//! Component Model **v0** (T2) — conteneur `\0asm 0x0d 0x00 0x01
//! 0x00` : sections, modules core imbriqués (parsés par `bin`),
//! instanciation feuille (sans `with`), alias d'exports core et
//! **résolution d'exports `(sort=core func)` → `Inst` maison**.
//! Canon/ABI canonique (strings/records), `with`, instances
//! composant → erreurs explicites, jamais de résultat faux.
//! Tout binaire malformé → `Err` propre (bornes par section).

use super::bin::Mod;
use super::rd::R;
use super::run::Inst;
use std::collections::BTreeMap;

/// `(instidx, nom_export_core)` — une fn core référencée au niveau
/// composant (via alias d'export d'instance).
type CoreFn = (usize, String);

/// Instance unifiée : `Real` = module core monté (`insts`),
/// `Inline` = ré-exports (nom → sortidx à résoudre à la demande).
pub enum CInst {
    Real(usize), // idx dans `insts`
    /// nom → (sort, csort, idx) — `0xff` csort = sortidx core.
    Inline(BTreeMap<String, (u8, u8, u32)>),
}

pub struct Comp {
    /// `Option` : `inst_mod` consomme le module (`.take()`).
    pub mods: Vec<Option<Mod>>,
    pub insts: Vec<Inst>,
    /// Espace unifié des instances **core** (sec 2) ET composant
    /// (sec 5) — les alias n'y distinguent pas les niveaux.
    pub cinsts: Vec<CInst>,
    /// Espace index `core func` composant (alias d'exports).
    pub core_funcs: Vec<CoreFn>,
    /// nom → (idx `insts` réel, nom_export_core) — résolu.
    pub exports: BTreeMap<String, CoreFn>,
    pub notes: Vec<String>, // sections vues mais hors v0
}

impl Comp {
    pub fn new() -> Self {
        Self {
            mods: Vec::new(), insts: Vec::new(), cinsts: Vec::new(),
            core_funcs: Vec::new(), exports: BTreeMap::new(),
            notes: Vec::new(),
        }
    }
    pub fn note(&mut self, s: &str) {
        self.notes.push(s.into());
    }
    /// `(csort, idx)` espace core → `(instidx réel, nom export)` ;
    /// seul `func` (0x00) est suivi en v0.
    pub fn resolve_core(&self, cs: u8, ix: u32) -> Option<CoreFn> {
        if cs == 0x00 {
            self.core_funcs.get(ix as usize).cloned()
        } else {
            None
        }
    }
    /// Alias dans une `CInst` → fn core `(instidx réel, nom)`.
    pub fn inst_export(&self, ii: u32, n: &str) -> Option<CoreFn> {
        match self.cinsts.get(ii as usize)? {
            CInst::Real(r) => Some((*r, n.to_string())),
            CInst::Inline(m) => {
                let (so, cs, ix) = *m.get(n)?;
                if so == 0x00 {
                    self.resolve_core(cs, ix)
                } else {
                    None
                }
            }
        }
    }
}

pub(super) fn str_of(r: &mut R) -> Result<String, String> {
    let n = r.u32()? as usize;
    r.need(n)?;
    let s = String::from_utf8_lossy(&r.b[r.i..r.i + n]).into_owned();
    r.i += n;
    Ok(s)
}

/// `nameattributes` : 0x00/0x01 `len+name`, 0x02 `len+name+attrs`
/// (attributs lus et ignorés — nom conservé).
pub(super) fn extername(r: &mut R) -> Result<String, String> {
    let tag = r.u8()?;
    if tag > 2 {
        return Err("composant : nameattributes inconnu".into());
    }
    let s = str_of(r)?;
    if tag == 2 {
        for _ in 0..r.u32()? {
            match r.u8()? {
                0x00 => {
                    let n = r.u32()? as usize;
                    r.need(n)?;
                    r.i += n;
                }
                0x01 => {
                    semver(r)?;
                }
                _ => {
                    str_of(r)?;
                }
            }
        }
    }
    Ok(s)
}

/// `semversuffix` : `0x00` = 3 u32, sinon nom (pré/build).
pub(super) fn semver(r: &mut R) -> Result<(), String> {
    match r.u8()? {
        0x00 => {
            r.u32()?;
            r.u32()?;
            r.u32()?;
        }
        _ => {
            str_of(r)?;
        }
    }
    Ok(())
}

/// `sort` composant → (octet_sort, octet_csort_optionnel).
pub(super) fn sort(r: &mut R) -> Result<(u8, u8), String> {
    let s = r.u8()?;
    if s == 0x00 {
        let cs = r.u8()?;
        if cs > 0x12 {
            return Err("composant : core sort inconnu".into());
        }
        Ok((0, cs))
    } else if s <= 0x05 {
        Ok((s, 0xff))
    } else {
        Err("composant : sort inconnu".into())
    }
}

/// `sortidx` → (sort, csort(0xff=n/a), idx).
pub(super) fn sortidx(r: &mut R) -> Result<(u8, u8, u32), String> {
    let (s, cs) = sort(r)?;
    Ok((s, cs, r.u32()?))
}
