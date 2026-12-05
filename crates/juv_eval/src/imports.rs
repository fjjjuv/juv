//! Système de modules — `import "lib.juv" [as nom]`.
//!
//! 1. **Pré-passe** (`imports_resolve.rs`) : charge et abaisse les
//!    fichiers dans le MÊME graphe (dédup cross-fichiers).
//! 2. **Éval** (ici) : `Import` lie `Value::Module(idx)` dont l'env
//!    contient defs top-level + résultats du top-level (exécuté une
//!    fois — sémantique Python, cycles → module partiel).
//!
//! Tout l'état vit dans `Imports` (par run/session) — aucun registre
//! global : deux sessions ne se contaminent jamais.

use crate::env::Env;
use crate::error::EvalError;
use crate::eval_expr::Ctx;
use crate::eval_stmt::{register_fn_values, run_block};
use crate::value::Value;
use juv_gsp::{NodeId, NodeKind};
use std::collections::HashMap;
use std::sync::Mutex;

pub use crate::imports_resolve::{bind_name, resolve_imports, resolve_path};

/// Résolutions d'imports pour une exécution.
pub struct Imports {
    /// chemin (littéral ou canonique) → racine du module dans le graphe
    pub roots: HashMap<String, NodeId>,
    /// racine → index d'env (top-level déjà exécuté ?)
    built: Mutex<HashMap<NodeId, u32>>,
    /// envs des modules — `Value::Module(i)` indexe ici
    envs: Mutex<Vec<Env>>,
    /// fn → env de définition (portée lexicale des fns de module)
    homes: Mutex<HashMap<u32, Env>>,
}

impl Imports {
    pub fn new() -> Self {
        Self {
            roots: HashMap::new(),
            built: Mutex::new(HashMap::new()),
            envs: Mutex::new(Vec::new()),
            homes: Mutex::new(HashMap::new()),
        }
    }

    /// `Value::Module(i)` → env du module.
    pub fn env_of(&self, i: u32) -> Option<Env> {
        self.envs.lock().unwrap().get(i as usize).cloned()
    }

    /// Env de définition d'une fonction de module (si connue).
    pub fn home_of(&self, idx: u32) -> Option<Env> {
        self.homes.lock().unwrap().get(&idx).cloned()
    }
}

/// Construit (ou récupère) l'env d'un module : env fraîche + defs
/// top-level + exécution du top-level (une fois — cache par NodeId).
pub fn build_module_env(
    ctx: &Ctx,
    root: NodeId,
    line: u32,
) -> Result<u32, EvalError> {
    if let Some(&i) = ctx.imports.built.lock().unwrap().get(&root) {
        return Ok(i);
    }
    let env = Env::root();
    register_fn_values(&env, &[]); // builtins visibles dans le module
    let NodeKind::Module(stmts) = ctx.g.kind(root) else {
        return Err(EvalError::new("import : racine invalide", line));
    };
    for &s in stmts {
        if let NodeKind::FnDef { name, .. } = ctx.g.kind(s) {
            if let Some(v) = ctx.resolve.get(name) {
                env.set(name, v.clone());
                if let Value::Func(i) = v {
                    ctx.imports.homes.lock().unwrap().insert(*i, env.clone());
                }
            }
        }
    }
    // Enregistrer l'env AVANT le top-level : casse les cycles
    // d'imports (module partiellement initialisé, comme Python).
    let idx = {
        let mut es = ctx.imports.envs.lock().unwrap();
        es.push(env.clone());
        (es.len() - 1) as u32
    };
    ctx.imports.built.lock().unwrap().insert(root, idx);
    // Top-level exécuté UNE fois (imports, assigns, effets)
    run_block(ctx, &env, stmts)?;
    Ok(idx)
}

/// Évalue `import "p" [as n]` : lie `Value::Module(idx)` sous `n`.
pub fn eval_import(
    ctx: &Ctx,
    env: &Env,
    path: &str,
    alias: &Option<String>,
    line: u32,
) -> Result<(), EvalError> {
    let name = bind_name(path, alias);
    let root = ctx.imports.roots.get(path).copied().ok_or_else(|| {
        EvalError::new(format!("module '{path}' non résolu à la pré-passe"), line)
    })?;
    let idx = build_module_env(ctx, root, line)?;
    env.set(&name, Value::Module(idx));
    Ok(())
}
