//! Le store du GSP : DAG hash-consé.
//!
//! `intern()` déduplique : si un nœud identique existe, on retourne son
//! NodeId. Résultat : `fib(n-1)` n'existe qu'une fois même s'il apparaît
//! 10 fois dans le source — mémoire minimale, égalité structurelle = O(1).

use crate::node::{Node, NodeId, NodeKind};
use std::collections::HashMap;

/// Graphe sémantique : table de nœuds + index de déduplication.
#[derive(Debug, Default, Clone)]
pub struct Graph {
    nodes: Vec<Node>,
    /// hash du kind → NodeId (content-addressing)
    index: HashMap<NodeKind, NodeId>,
    /// racine du module courant
    pub root: Option<NodeId>,
    /// Traces d'exécution persistées avec le graphe (M4) :
    /// fn → signatures observées. Alimente la cristallisation.
    pub traces: std::collections::BTreeMap<
        String,
        std::collections::BTreeSet<String>,
    >,
    /// Preuves accumulées (I-6) : (fn, sig) → nb d'appels réussis.
    /// Chaque exécution tracée qui termine un appel renforce la
    /// preuve « cette signature tient » — tester = typer.
    pub proofs: std::collections::BTreeMap<(String, String), u64>,
    /// Erreurs comme données causales (M6) : (fn, sig, genre)
    /// → nb d'occurrences. Une erreur observée est une arête du
    /// graphe, pas juste un message : elle survit entre sessions.
    pub errs: std::collections::BTreeMap<(String, String, String), u64>,
    /// Coût appris (I-2) : NodeId → nb d'évaluations observées sous
    /// `juv trace`. L'extraction des e-classes préfère le membre le
    /// plus « chaud » = la forme que le programme a vraiment exercée.
    pub costs: std::collections::BTreeMap<NodeId, u64>,
    /// Coûts PPS mesurés (I-4) : impl liée → (ns cumulés, nb appels).
    /// La sélection `capable` repart informée entre runs — les
    /// sondes round-robin ne recommencent pas à chaque process.
    pub capcosts: std::collections::BTreeMap<String, (u64, u64)>,
    /// Fenêtre glissante des preuves (I-2) : (fn, sig) →
    /// (nb d'événements, masque des 64 derniers — bit=1 succès).
    /// `escore` la préfère aux compteurs à vie quand elle existe.
    pub pwins: std::collections::BTreeMap<(String, String), (u64, u64)>,
}

impl Graph {
    pub fn new() -> Self {
        Self::default()
    }

    /// Insère un nœud ou retourne l'id du nœud identique existant.
    /// NB : le span n'entre pas dans la déduplication (sémantique pure).
    pub fn intern(&mut self, kind: NodeKind, line: u32) -> NodeId {
        if let Some(&id) = self.index.get(&kind) {
            return id;
        }
        let id = self.nodes.len() as NodeId;
        self.nodes.push(Node::new(kind.clone(), line));
        self.index.insert(kind, id);
        id
    }

    /// Accès à un nœud.
    pub fn get(&self, id: NodeId) -> &Node {
        &self.nodes[id as usize]
    }

    pub fn kind(&self, id: NodeId) -> &NodeKind {
        &self.nodes[id as usize].kind
    }

    /// Nombre de nœuds distincts — la métrique "mémoire" du GSP.
    pub fn len(&self) -> usize {
        self.nodes.len()
    }

    pub fn is_empty(&self) -> bool {
        self.nodes.is_empty()
    }

    /// Taux de déduplication : 1.0 = aucun doublon éliminé.
    /// >1 = le graphe a compressé le programme.
    pub fn dedup_ratio(&self, inserted: usize) -> f64 {
        if self.nodes.is_empty() {
            1.0
        } else {
            inserted as f64 / self.nodes.len() as f64
        }
    }

    /// Anneaux de preuves : `src` (plus récent) concaténé APRÈS les
    /// événements déjà gardés — le masque garde les 64 derniers
    /// dans l'ordre (les nouveaux chassent les anciens).
    pub fn merge_pwin(
        &mut self,
        src: &std::collections::BTreeMap<(String, String), (u64, u64)>,
    ) {
        for (k, &(nn, nm)) in src {
            let e = self.pwins.entry(k.clone()).or_default();
            let keep = nn.min(64);
            e.1 = if keep >= 64 {
                nm
            } else {
                (e.1 << keep) | (nm & ((1u64 << keep) - 1))
            };
            e.0 = e.0.saturating_add(nn);
        }
    }

    /// Dump texte du graphe (debug / `juv graph`).
    pub fn dump(&self) -> String {
        let mut s = String::new();
        for (i, n) in self.nodes.iter().enumerate() {
            s.push_str(&format!("%{i:4} L{}  {:?}\n", n.line, n.kind));
        }
        s
    }
}
