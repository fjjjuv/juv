//! `get` / `assign` — lecture et écriture à travers la chaîne
//! de scopes (split from env.rs — ≤150-line cap).

use super::{vgen_bump, Env};
use crate::value::Value;

impl Env {
    /// Lookup walking up the scope chain (read lock per frame).
    /// A `global`-declared name reads at the ROOT only — never
    /// an enclosing fn's local (Python semantics). The parent
    /// check makes `global` a no-op AT the root (and stops
    /// get→root_env→get recursion on module-level decls).
    pub fn get(&self, name: &str) -> Option<Value> {
        if self.frame.parent.is_some() && self.is_global(name) {
            return self.root_env().get(name);
        }
        let v = self.frame.vars.read().unwrap().get(name).cloned();
        v.or_else(|| self.frame.parent.as_ref()?.get(name))
    }

    /// Writes in the frame owning the name, else in the innermost
    /// real scope. A name declared `global` writes at the root.
    /// Block frames (match arms, except bodies, comprehensions)
    /// are write-transparent; the nearest non-root ancestor
    /// owning `name` takes the write (implicit capture). The
    /// ROOT is an owner only for top-level code — inside a
    /// fn/class, writing the module needs `global`, else
    /// `x = 1` would silently overwrite a module var or a
    /// builtin sharing the name (`list = []` killed `list`).
    pub fn assign(&self, name: &str, v: Value) {
        if self.frame.parent.is_some() && self.is_global(name) {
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
        let mut scope = self;
        while !scope.frame.is_scope {
            match scope.frame.parent.as_ref() {
                Some(p) => scope = p,
                None => break,
            }
        }
        let mut cur = self.frame.parent.as_ref();
        while let Some(e) = cur {
            if e.frame.parent.is_none() {
                break;
            }
            if e.get_local(name).is_some() {
                e.assign(name, v);
                return;
            }
            cur = e.frame.parent.as_ref();
        }
        // Fallback: bind in `scope` (fn-local or module var) —
        // honoring a `global` decl on that scope. `.set` at the
        // root: `root.assign` here would loop (root_env == self).
        if scope.frame.parent.is_some() && scope.is_global(name) {
            self.root_env().set(name, v);
        } else {
            scope.set(name, v);
        }
    }
}
