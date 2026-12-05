//! Session d'évaluation persistante — le cœur du REPL.
//!
//! Le GSP est **append-only** : chaque saisie est descendue dans le
//! même graphe (NodeIds stables, déduplication entre lignes — taper
//! `x+1` dix fois n'ajoute qu'un nœud). L'environnement survit entre
//! les saisies. C'est l'embryon de la "compilation incrémentale totale".

use crate::env::Env;
use crate::error::Flow;
use crate::eval_expr::Ctx;
use crate::eval_stmt::{
    build_resolve, collect_fns_pub as collect_fns, register_fn_values, run_block,
};
use crate::value::Value;
use juv_gsp::{lower_module, Graph, NodeId, NodeKind};

/// Une session : graphe cumulatif + scope global persistant.
pub struct Session {
    pub g: Graph,
    env: Env,
    rt: crate::rt::Rt,
    base: std::path::PathBuf,
}

impl Default for Session {
    fn default() -> Self {
        Self::new()
    }
}

impl Session {
    pub fn new() -> Self {
        Self::at(std::path::PathBuf::from("."))
    }

    /// Session avec répertoire de base pour les `import`.
    pub fn at(base: std::path::PathBuf) -> Self {
        crate::init_parallelism();
        Self {
            g: Graph::new(),
            env: Env::root(),
            rt: crate::rt::Rt::new(),
            base,
        }
    }

    /// Évalue un fragment de source : parse, lower dans le graphe
    /// persistant, exécute les statements. Les fonctions déjà
    /// enregistrées restent ; les nouvelles s'ajoutent.
    /// Retourne la valeur de la dernière expression (écho REPL).
    pub fn eval_source(&mut self, src: &str) -> Result<Option<String>, String> {
        let module = juv_syntax::parse_source(src).map_err(|e| e.to_string())?;
        // Pré-passe : importer les fichiers AVANT de collecter les fns
        crate::imports::resolve_imports(
            &mut self.g,
            &module,
            &self.base,
            &mut self.rt.roots,
        )
        .map_err(|e| e.to_string())?;
        let root = lower_module(&mut self.g, &module);
        let fns = collect_fns(&self.g);
        register_fn_values(&self.env, &self.g, &fns);
        let resolve = build_resolve(&self.g, &fns);
        let ctx = Ctx { g: &self.g, fns: &fns, resolve: &resolve, rt: &self.rt };
        if let NodeKind::Module(stmts) = self.g.kind(root) {
            let flow = run_block(&ctx, &self.env, stmts)
                .map_err(|e| {
                    if e.propagate {
                        return "? hors fonction".to_string();
                    }
                    e.to_string()
                })?;
            if self.rt.yields_len() > 0 {
                return Err("yield hors fonction".into());
            }
            return match flow {
                Flow::Normal(Value::None) => Ok(None),
                Flow::Normal(v) => Ok(Some(format!("{v}"))),
                Flow::Return(_) | Flow::TailCall(_) => {
                    Err("return hors fonction".into())
                }
                Flow::Break | Flow::Continue => {
                    Err("break/continue hors boucle".into())
                }
            };
        }
        Ok(None)
    }

    /// Accès au graphe (pour `juv graph`, debug, métriques).
    pub fn graph(&self) -> &Graph {
        &self.g
    }

    /// NodeId racine du dernier module évalué (si besoin).
    pub fn root(&self) -> Option<NodeId> {
        self.g.root
    }

    /// Sauvegarde le GSP sur disque (format JUVG1).
    pub fn save_graph(&self, path: &str) -> Result<(), String> {
        let mut f = std::fs::File::create(path).map_err(|e| e.to_string())?;
        let mut w = std::io::BufWriter::new(&mut f);
        juv_gsp::persist::save(&self.g, &mut w).map_err(|e| e.to_string())?;
        use std::io::Write;
        w.flush().map_err(|e| e.to_string())
    }

    /// Remplace le GSP par celui d'un fichier (l'env est conservé ;
    /// les fonctions sont re-résolues à la prochaine évaluation).
    pub fn load_graph(&mut self, path: &str) -> Result<(), String> {
        let f = std::fs::File::open(path).map_err(|e| e.to_string())?;
        let mut r = std::io::BufReader::new(f);
        self.g = juv_gsp::persist::load(&mut r).map_err(|e| e.to_string())?;
        // Closures, homes et envs de modules pointaient vers l'ANCIEN
        // graphe : NodeIds obsolètes → Rt neuf réinitialise tout.
        self.rt = crate::rt::Rt::new();
        Ok(())
    }
}
