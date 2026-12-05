//! Registre des lambdas (closures) — `Value::Closure(i)` n'est qu'un
//! index ici. Le runtime (`juv_rt`) ne connaît que l'entier ; les
//! captures (env) et le corps (NodeId) vivent dans ce registre.
//!
//! Append-only pendant une session. `clear()` est appelé quand le
//! graphe est rechargé (les NodeIds deviendraient obsolètes).

use crate::env::Env;
use juv_gsp::NodeId;
use std::sync::{Mutex, OnceLock};

/// Définition d'une closure : params + corps (une expression) + env
/// capturé (les noms libres se résolvent dans cet env, pas le site
/// d'appel — portée lexicale).
pub struct ClosureDef {
    pub params: Vec<String>,
    pub body: NodeId,
    pub env: Env,
}

static CLOSURES: OnceLock<Mutex<Vec<ClosureDef>>> = OnceLock::new();

fn reg() -> &'static Mutex<Vec<ClosureDef>> {
    CLOSURES.get_or_init(|| Mutex::new(Vec::new()))
}

/// Enregistre une closure, retourne son index.
pub fn register(def: ClosureDef) -> u32 {
    let mut r = reg().lock().unwrap();
    r.push(def);
    (r.len() - 1) as u32
}

/// Récupère une closure par index (clone de params + env : le corps
/// reste dans le graphe).
pub fn get(i: u32) -> Option<(Vec<String>, NodeId, Env)> {
    let r = reg().lock().unwrap();
    r.get(i as usize)
        .map(|d| (d.params.clone(), d.body, d.env.clone()))
}

/// Vide le registre (appelé au rechargement du graphe : les NodeIds
/// enregistrés pointeraient vers un autre graphe).
pub fn clear() {
    reg().lock().unwrap().clear();
}
