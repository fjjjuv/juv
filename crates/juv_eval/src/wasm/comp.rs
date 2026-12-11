//! Component Model **v1** (T2) — conteneur `\0asm 0x0d 0x00 0x01
//! 0x00` : sections, modules core imbriqués (`bin`), instanciation
//! **with `with`** (fn imports→`wlink` pool, globals→value),
//! nested components (sec 4) instantiated on demand (sec 5),
//! `canon lift/lower` + ABI canonique (scalaires + string utf8),
//! aliases/imports/exports resolved. Never a wrong result: every
//! uncovered sort → explicit `Err`/`note`.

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

/// Component valtype reduced to covered cases (`Ty` = non-
/// primitive typeidx — lifting a composite → honest `Err`).
#[derive(Clone, Copy, Debug)]
pub enum CT {
    Bool, S(u8), U(u8), F(u8), Char, Str, Ty(u32),
}

/// Section-7 type kept: `Func` or dead weight (`Other`).
pub enum CTy {
    Func { ps: Vec<CT>, rs: Option<CT> },
    Other,
}

/// Fonction composant : `Lift` (core→composant) ou `Host`
/// (imported — never callable from the Juv host).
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

/// `with` value provided to a component `instantiate` —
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
    /// `Option`: `inst_mod` consumes the module (`.take()`).
    pub mods: Vec<Option<Mod>>,
    /// Raw bytes of nested components (sec 4) — instantiated
    /// on demand by `instantiate` (sec 5).
    pub comps: Vec<Vec<u8>>,
    /// Unified instance space (core sec 2 + component sec 5).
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
    /// `with`s provided at parse (component instantiated per sec 5).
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
    // with_map — 150 rule).
}

