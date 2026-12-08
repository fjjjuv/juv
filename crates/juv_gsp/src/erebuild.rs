//! Extraction canonique (`rebuild`) — chaque nœud devient le
//! kind du membre **choisi** de sa classe : le plus « chaud »
//! selon le coût appris (`g.costs`, I-2 : forme déjà exercée =
//! souvent déjà cristallisée/partagée) ; sans données → uf rep.
//! `rebuild_map` rend aussi la correspondance ancien→nouvel id
//! (le worker d'exploration y traduit les maps `costs` NodeId).

use crate::children::map_children;
use crate::egraph::EClasses;
use crate::escore::score;
use crate::graph::Graph;
use std::collections::HashMap;

impl EClasses {
    /// Extraction : le membre choisi par classe est celui que les
    /// traces ont le plus évalué (`g.costs` croisé preuves I-6).
    pub fn rebuild(&mut self, g: &Graph) -> Graph {
        self.rebuild_map(g).0
    }

    /// `rebuild` + la correspondance ancien→nouvel id (I-2 : le
    /// worker d'exploration y traduit les maps `costs` NodeId).
    pub fn rebuild_map(&mut self, g: &Graph) -> (Graph, Vec<u32>) {
        // Classe → membre préféré : celui que les traces réelles
        // ont le plus évalué. Égalité/sans données → le premier.
        let mut best: HashMap<u32, u32> = HashMap::new();
        for i in 0..g.len() as u32 {
            let rep = self.find(i);
            let cur = best.get(&rep).copied();
            let pick = match cur {
                None => rep,
                Some(b) => {
                    let (ci, cb) = (score(g, i), score(g, b));
                    if ci > cb { i } else { b }
                }
            };
            best.insert(rep, pick);
        }
        let mut out = Graph::new();
        let mut map = vec![0u32; g.len()];
        for i in 0..g.len() as u32 {
            let rep = self.find(i);
            let pick = best.get(&rep).copied().unwrap_or(rep);
            let kind =
                map_children(g.kind(pick), &mut |c| map[self.find(c) as usize]);
            map[i as usize] = out.intern(kind, g.get(pick).line);
        }
        out.root = g.root.map(|r| map[self.find(r) as usize]);
        (out, map)
    }
}
