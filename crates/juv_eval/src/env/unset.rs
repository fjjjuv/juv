//! `del x` — binding removal (split from env.rs — ≤150-line cap).

use super::{vgen_bump, Env};

impl Env {
    /// `del x` — removes the binding in the frame owning it
    /// (global-declared names → root, mirroring `assign`).
    /// `false` if the name is unbound.
    pub fn unset(&self, name: &str) -> bool {
        if self.frame.globals.read().unwrap().contains(name) {
            return self.root_env().unset(name);
        }
        if self.frame.vars.write().unwrap().remove(name).is_some() {
            vgen_bump();
            return true;
        }
        match &self.frame.parent {
            Some(p) => p.unset(name),
            None => false,
        }
    }

    /// `nonlocal x` — `x` must already be bound in an enclosing
    /// fn scope (any ancestor frame EXCEPT the root). Juv's
    /// `assign` already writes through to the nearest owner, so
    /// this is a validation marker, like Python's rule.
    pub fn declare_nonlocal(&self, name: &str) -> bool {
        let mut cur = self.frame.parent.as_ref();
        while let Some(e) = cur {
            if e.frame.parent.is_some()
                && e.frame.vars.read().unwrap().contains_key(name)
            {
                return true;
            }
            cur = e.frame.parent.as_ref();
        }
        false
    }

    /// All bound names in scope — "did you mean" candidates.
    pub fn names(&self) -> Vec<String> {
        let mut out: Vec<String> = self.frame.vars.read().unwrap().keys().cloned().collect();
        if let Some(p) = &self.frame.parent {
            out.extend(p.names());
        }
        out
    }
}
