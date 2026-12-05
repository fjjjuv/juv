//! Environnements : chaîne de scopes (frame courante → parent → ...).
//!
//! Une frame est un `RwLock<HashMap>` dans un `Arc` : les lectures
//! concurrentes (lookup parallèle des deux branches causales) ne se
//! bloquent pas entre elles — sinon le parallélisme se serialise sur
//! le mutex du scope global à chaque lookup.

use crate::value::Value;
use std::collections::HashMap;
use std::sync::{Arc, RwLock};

/// Frame de scope : variables locales + lien vers le parent.
struct Frame {
    vars: RwLock<HashMap<String, Value>>,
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
        Self { frame: Arc::new(Frame { vars: RwLock::new(HashMap::new()), parent: None }) }
    }

    /// Scope enfant (corps de fonction, bloc).
    pub fn child(&self) -> Self {
        Self {
            frame: Arc::new(Frame {
                vars: RwLock::new(HashMap::new()),
                parent: Some(self.clone()),
            }),
        }
    }

    /// Lie un nom dans la frame courante.
    pub fn set(&self, name: &str, v: Value) {
        self.frame.vars.write().unwrap().insert(name.to_string(), v);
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
    pub fn assign(&self, name: &str, v: Value) {
        if self.frame.vars.read().unwrap().contains_key(name) {
            self.frame.vars.write().unwrap().insert(name.to_string(), v);
        } else if let Some(p) = &self.frame.parent {
            if p.has_local(name) {
                p.assign(name, v);
                return;
            }
            self.set(name, v);
        } else {
            self.set(name, v);
        }
    }

    fn has_local(&self, name: &str) -> bool {
        self.frame.vars.read().unwrap().contains_key(name)
    }
}
