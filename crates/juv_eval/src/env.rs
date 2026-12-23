//! Environments: scope chain (current frame → parent → ...).
//!
//! A frame is a `RwLock<HashMap>` inside an `Arc`: concurrent
//! reads (parallel lookup of the two causal branches) don't
//! block each other — otherwise parallelism would serialize
//! on the global scope's mutex at every lookup.

use crate::value::Value;
use std::collections::{HashMap, HashSet};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, RwLock};

/// Global binding generation — bumped on EVERY variable
/// write (`set`/`assign`, any scope); the VM's `LoadG`
/// inline caches compare it to invalidate. 64 bits:
/// never overflows in practice.
static VGEN: AtomicU64 = AtomicU64::new(1);
pub(crate) fn vgen() -> u64 {
    VGEN.load(Ordering::Relaxed)
}
fn vgen_bump() {
    VGEN.fetch_add(1, Ordering::Relaxed);
}

/// Scope frame: local variables + link to the parent.
/// `globals` = names declared `global x` in this scope (writes →
/// root, like Python).
struct Frame {
    vars: RwLock<HashMap<String, Value>>,
    globals: RwLock<HashSet<String>>,
    parent: Option<Env>,
}

/// Scope = shareable pointer to a frame.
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

    /// Child scope (function body, block).
    pub fn child(&self) -> Self {
        Self {
            frame: Arc::new(Frame {
                vars: RwLock::new(HashMap::new()),
                globals: RwLock::new(HashSet::new()),
                parent: Some(self.clone()),
            }),
        }
    }

    /// `global x` — assignments of `x` in THIS scope go to the
    /// root (reads already follow the parent chain).
    pub fn declare_global(&self, name: &str) {
        self.frame.globals.write().unwrap().insert(name.to_string());
    }

    /// The root (module) frame at the end of the chain.
    pub fn root_env(&self) -> Env {
        match &self.frame.parent {
            Some(p) => p.root_env(),
            None => self.clone(),
        }
    }

    /// Binds a name in the current frame.
    pub fn set(&self, name: &str, v: Value) {
        // `get_mut` first: rewriting doesn't re-allocate the key.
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

    /// Root (module) frame? A `def` under root captures
    /// nothing — the VM can bind it as a direct `Func`.
    pub fn is_root(&self) -> bool {
        self.frame.parent.is_none()
    }

    /// Same underlying frame? (pointer — VM inline cache:
    /// the `LoadG` cache is only valid under `Compiled.home`.)
    pub(crate) fn same_env(&self, other: &Env) -> bool {
        Arc::ptr_eq(&self.frame, &other.frame)
    }

    /// Lookup in the current frame ONLY (fast path:
    /// thread-local frame → uncontended lock).
    pub fn get_local(&self, name: &str) -> Option<Value> {
        self.frame.vars.read().unwrap().get(name).cloned()
    }

    /// Lookup walking up the scope chain (read lock per frame).
    pub fn get(&self, name: &str) -> Option<Value> {
        let v = self.frame.vars.read().unwrap().get(name).cloned();
        match v {
            Some(val) => Some(val),
            None => self.frame.parent.as_ref()?.get(name),
        }
    }

    /// All bound names in scope (current frame + ancestors) —
    /// the candidate set for "did you mean" suggestions.
    pub fn names(&self) -> Vec<String> {
        let mut out: Vec<String> =
            self.frame.vars.read().unwrap().keys().cloned().collect();
        if let Some(p) = &self.frame.parent {
            out.extend(p.names());
        }
        out
    }

    /// Writes in the frame owning the name, else in the current one.
    /// A name declared `global` writes at the root, period.
    /// The lookup walks the WHOLE scope chain — `m = 1` in
    /// an `if` nested in a `for` must find the fn's `m`.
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
