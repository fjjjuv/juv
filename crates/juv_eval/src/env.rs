//! Environnements : chaîne de scopes (frame courante → parent → ...).
//!
//! Une frame est un `RwLock<HashMap>` dans un `Arc` : les lectures
//! concurrentes (lookup parallèle des deux branches causales) ne se
//! bloquent pas entre elles — sinon le parallélisme se serialise sur
//! le mutex du scope global à chaque lookup.

use crate::value::Value;
use std::collections::{HashMap, HashSet};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, RwLock};

/// Génération globale des liaisons — bumpée à CHAQUE écriture de
/// variable (`set`/`assign`, tout scope) ; les inline-caches
/// `LoadG` de la VM la comparent pour invalider. 64 bits : ne
/// déborde jamais en pratique.
static VGEN: AtomicU64 = AtomicU64::new(1);
pub(crate) fn vgen() -> u64 {
    VGEN.load(Ordering::Relaxed)
}
fn vgen_bump() {
    VGEN.fetch_add(1, Ordering::Relaxed);
}

/// Frame de scope : variables locales + lien vers le parent.
/// `globals` = noms déclarés `global x` dans ce scope (écriture →
/// racine, comme Python).
struct Frame {
    vars: RwLock<HashMap<String, Value>>,
    globals: RwLock<HashSet<String>>,
    parent: Option<Env>,
}

/// Scope = pointeur partageable vers une frame.
#[derive(Clone)]
pub struct Env {
    frame: Arc<Frame>,
}

impl Env {
    /// Scope racine (globales).
    pub fn root() -> Self {
        Self {
            frame: Arc::new(Frame {
                vars: RwLock::new(HashMap::new()),
                globals: RwLock::new(HashSet::new()),
                parent: None,
            }),
        }
    }

    /// Scope enfant (corps de fonction, bloc).
    pub fn child(&self) -> Self {
        Self {
            frame: Arc::new(Frame {
                vars: RwLock::new(HashMap::new()),
                globals: RwLock::new(HashSet::new()),
                parent: Some(self.clone()),
            }),
        }
    }

    /// `global x` — les assignations de `x` dans CE scope vont à la
    /// racine (les lectures suivent déjà la chaîne de parents).
    pub fn declare_global(&self, name: &str) {
        self.frame.globals.write().unwrap().insert(name.to_string());
    }

    /// La frame racine (module) en bout de chaîne.
    pub fn root_env(&self) -> Env {
        match &self.frame.parent {
            Some(p) => p.root_env(),
            None => self.clone(),
        }
    }

    /// Lie un nom dans la frame courante.
    pub fn set(&self, name: &str, v: Value) {
        // `get_mut` d'abord : une réécriture ne re-alloue pas la clé.
        let mut m = self.frame.vars.write().unwrap();
        match m.get_mut(name) {
            Some(s) => *s = v,
            None => {
                m.insert(name.to_string(), v);
            }
        }
        drop(m);
        vgen_bump();
    }

    /// Frame racine (module) ? Un `def` sous racine ne capture
    /// rien — la VM peut le lier en `Func` direct.
    pub fn is_root(&self) -> bool {
        self.frame.parent.is_none()
    }

    /// Même frame sous-jacente ? (pointeur — inline cache VM :
    /// le cache `LoadG` n'est valable que sous `Compiled.home`.)
    pub(crate) fn same_env(&self, other: &Env) -> bool {
        Arc::ptr_eq(&self.frame, &other.frame)
    }

    /// Recherche dans la frame courante UNIQUEMENT (chemin rapide :
    /// frame locale propre au thread → lock non contentié).
    pub fn get_local(&self, name: &str) -> Option<Value> {
        self.frame.vars.read().unwrap().get(name).cloned()
    }

    /// Recherche remontant la chaîne de scopes (read lock par frame).
    pub fn get(&self, name: &str) -> Option<Value> {
        let v = self.frame.vars.read().unwrap().get(name).cloned();
        match v {
            Some(val) => Some(val),
            None => self.frame.parent.as_ref()?.get(name),
        }
    }

    /// Écrit dans la frame qui possède le nom, sinon dans la courante.
    /// Un nom déclaré `global` écrit à la racine, point.
    /// La recherche remonte TOUTE la chaîne de scopes — `m = 1` dans
    /// un `if` imbriqué dans un `for` doit trouver le `m` de la fn.
    pub fn assign(&self, name: &str, v: Value) {
        if self.frame.globals.read().unwrap().contains(name) {
            self.root_env().set(name, v);
            return;
        }
        // Chemin chaud fusionné : un seul write-lock (au lieu de
        // read contains_key + write insert) et zéro alloc.
        {
            let mut m = self.frame.vars.write().unwrap();
            if let Some(s) = m.get_mut(name) {
                *s = v;
                drop(m);
                vgen_bump();
                return;
            }
        }
        if let Some(p) = &self.frame.parent {
            if p.get(name).is_some() {
                p.assign(name, v);
            } else {
                self.set(name, v);
            }
        } else {
            self.set(name, v);
        }
    }
}
