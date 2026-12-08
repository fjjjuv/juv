//! Réécriture du GSP — première pierre des e-classes (D5) :
//! `optimize(g)` reconstruit le graphe en appliquant des règles
//! **sûres** bottom-up (les enfants sont déjà simplifiés).
//!
//! ⚠️ Juv est dynamiquement typé : `x + 0 → x` serait FAUX (`"a" + 0`
//! est une erreur runtime ; `l * 1` ≠ `l` en identité). On ne plie que
//! les opérandes **littéraux** et les conditions constantes — mêmes
//! valeurs, mêmes types, mêmes effets : sémantique strictement égale.

use crate::children::map_children;
use crate::graph::Graph;
use crate::node::NodeId;

/// Reconstruit le graphe : pliage constant + croissance des
/// équivalences (I-2) + saturation d'égalité → extraction
/// canonique guidée par le coût appris.
pub fn optimize(g: &Graph) -> Graph {
    explore(g).0
}

/// `optimize` complet + artefacts pour le worker en tâche de fond
/// (I-2) : graphe exploré, correspondance **composée** ancien→
/// nouvel id (pour traduire `costs`), nombre de classes (report).
pub fn explore(g: &Graph) -> (Graph, Vec<u32>, usize) {
    let (folded, mf) = fold_map(g);
    let mut ec = crate::egraph::EClasses::saturate(&folded);
    let n = ec.n_classes();
    let (og, mr) = ec.rebuild_map(&folded);
    // Compose g → folded → explored.
    let map = (0..g.len() as u32)
        .map(|i| mr[mf[i as usize] as usize])
        .collect();
    (og, map, n)
}

/// I-2 — après `join` du worker : transplante les métadonnées
/// runtime (traces/preuves/erreurs/fenêtres) du graphe évalué
/// dans le graphe exploré, en traduisant `costs` par la map.
/// À appeler juste avant la persistance `.gspdb`.
pub fn merge_explored(g: &mut Graph, pg: &mut Graph, xmap: &[u32]) {
    pg.traces = std::mem::take(&mut g.traces);
    pg.proofs = std::mem::take(&mut g.proofs);
    pg.errs = std::mem::take(&mut g.errs);
    pg.pwins = std::mem::take(&mut g.pwins);
    pg.capcosts = std::mem::take(&mut g.capcosts);
    for (t, n) in std::mem::take(&mut g.costs) {
        if let Some(&d) = xmap.get(t as usize) {
            *pg.costs.entry(d).or_insert(0) += n;
        }
    }
}

/// Passe 1 : pliage bottom-up des littéraux et conditions constantes.
pub fn fold(g: &Graph) -> Graph {
    fold_map(g).0
}

/// `fold` + correspondance ancien→nouvel id (composition I-2).
pub fn fold_map(g: &Graph) -> (Graph, Vec<u32>) {
    let mut out = Graph::new();
    let mut map = vec![0u32; g.len()];
    for i in 0..g.len() {
        let node = g.get(i as NodeId);
        let kind = map_children(&node.kind, &mut |c| map[c as usize]);
        let kind = crate::rfold::simplify(kind, &mut out);
        map[i] = out.intern(kind, node.line);
    }
    out.root = g.root.map(|r| map[r as usize]);
    (out, map)
}

