//! Component Model **v1** (T2) — conteneur `\0asm 0x0d 0x00 0x01
//! 0x00` : sections, modules core imbriqués (`bin`), instanciation
//! **avec `with`** (imports fn→pool `wlink`, globales→valeur),
//! composants imbriqués (sec 4) instanciés à la demande (sec 5),
//! `canon lift/lower` + ABI canonique (scalaires + string utf8),
//! alias/imports/exports résolus. Jamais de résultat faux : tout
//! sort non couvert → `Err`/`note` explicite.

use super::bin::Mod;
use std::collections::BTreeMap;
use std::sync::Arc;

/// `(instidx pool, nom_export_core)` — fn core vue du composant.
pub type CoreFn = (u32, String);

/// Options canon (`canon lift`) : encodage (0=utf8) + mémoire +
/// realloc + post-return (résolus en `CoreFn`).
#[derive(Clone, Default)]
pub struct CanonOpts {
    pub enc: u8,
    pub mem: Option<u32>,
    pub realloc: Option<CoreFn>,
    pub post: Option<CoreFn>,
}

/// Valtype composant ramenée aux cas couverts (`Ty` = typeidx non
/// primitif — lift sur composite → `Err` honnête).
#[derive(Clone, Copy, Debug)]
pub enum CT {
    Bool, S(u8), U(u8), F(u8), Char, Str, Ty(u32),
}

/// Type de section 7 conservé : `Func` ou poids mort (`Other`).
pub enum CTy {
    Func { ps: Vec<CT>, rs: Option<CT> },
    Other,
}

/// Fonction composant : `Lift` (core→composant) ou `Host`
/// (importée — jamais appelable depuis l'hôte Juv).
#[derive(Clone)]
pub enum CFunc {
    Lift { cf: CoreFn, o: CanonOpts, ps: Vec<CT>, rs: Option<CT> },
    Host(String),
}

/// Valeur d'export résolue — `Glob` porte `(pool_idx, gidx)`.
#[derive(Clone)]
pub enum ExVal {
    Core(CoreFn),
    Func(u32),
    Inst(u32),
    Glob(u32, u32),
}

/// Valeur `with` fournie à un `instantiate` de composant —
/// résolue et clonable (index spaces du parent).
#[derive(Clone)]
pub enum Prov {
    Func(CFunc),
    Inst(CInst),
    Comp(Vec<u8>),
    Type(CTy),
}

impl Clone for CTy {
    fn clone(&self) -> Self {
        match self {
            CTy::Func { ps, rs } => CTy::Func { ps: ps.clone(), rs: *rs },
            CTy::Other => CTy::Other,
        }
    }
}

/// Instance unifiée : `Real` = module core monté (index `WPOOL`),
/// `Inline` = ré-exports, `Nested` = composant instancié (sec 5).
#[derive(Clone)]
pub enum CInst {
    Real(u32),
    /// nom → (sort, csort, idx) — `0xff` csort = sortidx core.
    Inline(BTreeMap<String, (u8, u8, u32)>),
    Nested(Arc<Comp>),
}

pub struct Comp {
    /// `Option` : `inst_mod` consomme le module (`.take()`).
    pub mods: Vec<Option<Mod>>,
    /// Octets bruts des composants imbriqués (sec 4) — instanciés
    /// à la demande par `instantiate` (sec 5).
    pub comps: Vec<Vec<u8>>,
    /// Espace unifié des instances (core sec 2 + composant sec 5).
    pub cinsts: Vec<CInst>,
    /// Index space `core func` composant (alias, lower).
    pub core_funcs: Vec<CoreFn>,
    /// Index space `core global` (alias d'exports globaux).
    pub core_globs: Vec<(u32, u32)>,
    /// Index space `func` composant (canon lift, imports).
    pub funcs: Vec<CFunc>,
    /// Types section 7 (functypes utiles au lift).
    pub tys: Vec<CTy>,
    /// nom → export résolu.
    pub exports: BTreeMap<String, ExVal>,
    /// `with` fournis au parse (composant instancié par sec 5).
    pub provided: BTreeMap<String, Prov>,
    pub notes: Vec<String>,
}

impl Comp {
    pub fn new() -> Self {
        Self {
            mods: Vec::new(), comps: Vec::new(), cinsts: Vec::new(),
            core_funcs: Vec::new(), core_globs: Vec::new(),
            funcs: Vec::new(), tys: Vec::new(),
            exports: BTreeMap::new(), provided: BTreeMap::new(),
            notes: Vec::new(),
        }
    }
    pub fn note(&mut self, s: &str) {
        self.notes.push(s.into());
    }
    // Résolution d'index spaces : `comp6` (resolve/inst_sort/
    // with_map — règle 150).
}

