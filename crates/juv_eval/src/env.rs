//! Environments: scope chain (current frame → parent → ...).
//!
//! A frame is a `RwLock<HashMap>` inside an `Arc`: concurrent
//! reads (parallel lookup of the two causal branches) don't
//! block each other — otherwise parallelism would serialize
//! on the global scope's mutex at every lookup.

use crate::value::Value;
use std::collections::{HashMap, HashSet};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, RwLock};

mod assign;
mod unset;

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
/// `globals` = names declared `global x` in this scope (reads AND
/// writes → root, like Python); `has_globals` = cheap fast-path
/// flag so `get`/`assign` skip the set lock when nothing was
/// declared. `is_scope` = real lexical boundary (root, fn call,
/// class body) — block children (match arms, except bodies,
/// comprehensions, state/capture envs) stay write-transparent:
/// `x = v` inside one binds in the enclosing real scope.
struct Frame {
    vars: RwLock<HashMap<String, Value>>,
    globals: RwLock<HashSet<String>>,
    has_globals: AtomicBool,
    is_scope: bool,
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
                has_globals: AtomicBool::new(false),
                is_scope: true,
                parent: None,
            }),
        }
    }

    /// Transparent child frame — writes pass through to the
    /// enclosing real scope (match arms, except bodies, …).
    pub fn child(&self) -> Self {
        self.frame_child(false)
    }

    /// Child that IS a lexical boundary — fn call, class body.
    pub fn child_scope(&self) -> Self {
        self.frame_child(true)
    }

    fn frame_child(&self, is_scope: bool) -> Self {
        Self {
            frame: Arc::new(Frame {
                vars: RwLock::new(HashMap::new()),
                globals: RwLock::new(HashSet::new()),
                has_globals: AtomicBool::new(false),
                is_scope,
                parent: Some(self.clone()),
            }),
        }
    }

    /// `global x` — reads AND assignments of `x` in THIS scope go
    /// to the root (Python semantics).
    pub fn declare_global(&self, name: &str) {
        self.frame.has_globals.store(true, Ordering::Relaxed);
        self.frame.globals.write().unwrap().insert(name.to_string());
    }

    /// Is `name` `global`-declared in this frame?
    fn is_global(&self, name: &str) -> bool {
        self.frame.has_globals.load(Ordering::Relaxed)
            && self.frame.globals.read().unwrap().contains(name)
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
}
