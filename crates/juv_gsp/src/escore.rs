//! Helpers d'extraction — extraits de `egraph.rs` (règle
//! ≤150 lignes/fichier) : score membre croisé coût×preuves,
//! pureté d'opérande pour les réécritures.

use crate::graph::Graph;
use crate::node::{NodeId, NodeKind};

/// Score d'un membre pour l'extraction : coût brûlé mesuré,
/// croisé avec les preuves I-6 quand le membre est un `Call`
/// — `coût × (1+PRF) / (1+ERR)` : une cible prouvée prime sur
/// une forme équivalente dont la cible échoue en traces.
pub(super) fn score(g: &Graph, i: u32) -> u64 {
    let c = g.costs.get(&i).copied().unwrap_or(0);
    let NodeKind::Call { func, .. } = g.kind(i) else {
        return c;
    };
    let NodeKind::Ident(f) = g.kind(*func) else {
        return c;
    };
    let (mut prf, mut err, mut win) = (0u64, 0u64, false);
    // Fenêtre glissante (I-2) : les 64 derniers appels bornent la
    // preuve — un historique énorme ne fige pas le score, une
    // cible qui se met à échouer bascule en ≤64 appels.
    for ((name, _), (n, m)) in &g.pwins {
        if name == f {
            let filled = (*n).min(64);
            let ok = m.count_ones() as u64;
            prf += ok;
            err += filled - ok;
            win = true;
        }
    }
    if !win {
        for ((name, _), n) in &g.proofs {
            if name == f {
                prf += n;
            }
        }
        for ((name, _, _), n) in &g.errs {
            if name == f {
                err += n;
            }
        }
    }
    ((c as u128 * (1 + prf as u128)) / (1 + err as u128)) as u64
}

/// Opérande pure : littéral ou ident (pas d'effet de bord connu —
/// Call/MethodCall/Index exclus).
pub(super) fn pure(g: &Graph, id: NodeId) -> bool {
    use NodeKind::*;
    matches!(
        g.kind(id),
        Int(_) | Float(_) | Str(_) | Bool(_) | NoneLit | Ident(_)
    )
}

#[cfg(test)]
mod t {
    use super::*;

    fn call(g: &mut Graph, f: &str) -> u32 {
        let c = g.intern(NodeKind::Ident(f.into()), 1);
        g.intern(NodeKind::Call { func: c, args: vec![] }, 1)
    }

    #[test]
    fn proofs_boost_errs_penalize() {
        let mut g = Graph::new();
        let a = call(&mut g, "ok_f"); // prouvée
        let b = call(&mut g, "bad_f"); // fautive
        let x = g.intern(NodeKind::Int(1), 1);
        for i in [a, b, x] {
            g.costs.insert(i, 100);
        }
        g.proofs.insert(("ok_f".into(), "int".into()), 9);
        g.errs
            .insert(("bad_f".into(), "int".into(), "neg".into()), 4);
        // non-Call : coût nu ; Call prouvée : ×10 ; Call fautive : ÷5
        assert_eq!(score(&g, x), 100);
        assert_eq!(score(&g, a), 1000);
        assert_eq!(score(&g, b), 20);
    }

    #[test]
    fn pwin_bounds_evidence_to_recent() {
        let mut g = Graph::new();
        let a = call(&mut g, "a_f");
        let b = call(&mut g, "b_f");
        for i in [a, b] {
            g.costs.insert(i, 100);
        }
        // a_f : masse historique de preuves MAIS fenêtre = 4 récents
        // moitié faux → (1+2)/(1+2) = 1 → score = coût nu.
        g.proofs.insert(("a_f".into(), "int".into()), 9000);
        g.pwins.insert(("a_f".into(), "int".into()), (4, 0b1010));
        // b_f : pas de fenêtre → compteurs à vie (comportement
        // d'origine) : ×10.
        g.proofs.insert(("b_f".into(), "int".into()), 9);
        assert_eq!(score(&g, a), 100); // fenêtre : 2 ok / 2 err
        assert_eq!(score(&g, b), 1000); // à vie : 9 ok / 0 err
    }
}
