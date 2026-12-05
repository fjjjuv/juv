//! Session d'évaluation persistante — le cœur du REPL.
//!
//! Le GSP est **append-only** : chaque saisie est descendue dans le
//! même graphe (NodeIds stables, déduplication entre lignes — taper
//! `x+1` dix fois n'ajoute qu'un nœud). L'environnement survit entre
//! les saisies. C'est l'embryon de la "compilation incrémentale totale".

use crate::env::Env;
use crate::eval_expr::Ctx;
use crate::eval_stmt::{
    build_resolve, collect_fns_pub as collect_fns, register_fn_values, run_block,
};
use juv_gsp::{lower_module, Graph, NodeId, NodeKind};

/// Une session : graphe cumulatif + scope global persistant.
pub struct Session {
    pub g: Graph,
    env: Env,
}

impl Default for Session {
    fn default() -> Self {
        Self::new()
    }
}

impl Session {
    pub fn new() -> Self {
        crate::init_parallelism();
        Self { g: Graph::new(), env: Env::root() }
    }

    /// Évalue un fragment de source : parse, lower dans le graphe
    /// persistant, exécute les statements. Les fonctions déjà
    /// enregistrées restent ; les nouvelles s'ajoutent.
    pub fn eval_source(&mut self, src: &str) -> Result<(), String> {
        let module = juv_syntax::parse_source(src).map_err(|e| e.to_string())?;
        let root = lower_module(&mut self.g, &module);
        let fns = collect_fns(&self.g);
        register_fn_values(&self.env, &fns);
        let resolve = build_resolve(&fns);
        let ctx = Ctx { g: &self.g, fns: &fns, resolve: &resolve };
        if let NodeKind::Module(stmts) = self.g.kind(root) {
            run_block(&ctx, &self.env, stmts).map_err(|e| e.to_string())?;
        }
        Ok(())
    }

    /// Accès au graphe (pour `juv graph`, debug, métriques).
    pub fn graph(&self) -> &Graph {
        &self.g
    }

    /// NodeId racine du dernier module évalué (si besoin).
    pub fn root(&self) -> Option<NodeId> {
        self.g.root
    }
}
