//! Extraction helpers — extracted from `egraph.rs` (≤150
//! lines/file rule): member score crossing cost×proofs, operand
//! purity for rewrites.

use crate::graph::Graph;
use crate::node::{NodeId, NodeKind};

/// Member score for extraction: measured burned cost, crossed
/// with I-6 proofs when the member is a `Call` —
/// `cost × (1+PRF) / (1+ERR)`: a proven target beats an equivalent
/// form whose target fails in traces.
pub(super) fn score(g: &Graph, i: u32) -> u64 {
    let c = g.costs.get(&i).copied().unwrap_or(0);
    let NodeKind::Call { func, .. } = g.kind(i) else {
        return c;
    };
    let NodeKind::Ident(f) = g.kind(*func) else {
        return c;
    };
    let (mut prf, mut err, mut win) = (0u64, 0u64, false);
    // Sliding window (I-2): the last 64 calls bound the proof — a
    // huge history does not freeze the score, a target that starts
    // failing flips in ≤64 calls.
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

/// Pure operand: literal or ident (no known side effect —
/// Call/MethodCall/Index excluded).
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
        let a = call(&mut g, "ok_f"); // proven
        let b = call(&mut g, "bad_f"); // failing
        let x = g.intern(NodeKind::Int(1), 1);
        for i in [a, b, x] {
            g.costs.insert(i, 100);
        }
        g.proofs.insert(("ok_f".into(), "int".into()), 9);
        g.errs
            .insert(("bad_f".into(), "int".into(), "neg".into()), 4);
        // non-Call: bare cost; proven Call: ×10; failing Call: ÷5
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
        // a_f: big historical proof mass BUT window = 4 recent
        // half wrong → (1+2)/(1+2) = 1 → score = bare cost.
        g.proofs.insert(("a_f".into(), "int".into()), 9000);
        g.pwins.insert(("a_f".into(), "int".into()), (4, 0b1010));
        // b_f: no window → lifetime counters (original
        // behavior): ×10.
        g.proofs.insert(("b_f".into(), "int".into()), 9);
        assert_eq!(score(&g, a), 100); // window: 2 ok / 2 err
        assert_eq!(score(&g, b), 1000); // lifetime: 9 ok / 0 err
    }
}
