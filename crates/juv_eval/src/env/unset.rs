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
}
