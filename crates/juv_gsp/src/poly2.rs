//! Helpers de l'IR polyédrique (M8) : expressions affines,
//! bornes `range`, extraction des refs `A[i]` et vecteurs de
//! distance — extraits de `poly.rs`.

use crate::graph::Graph;
use crate::node::{NodeId, NodeKind};
use crate::poly::{Affine, Bound, Ref};

/// `c + Σ cᵢ·xᵢ` — termes triés, coeff nuls éliminés.
pub fn aff(c: i64, t: Vec<(String, i64)>) -> Affine {
    let mut t: Vec<_> = t.into_iter().filter(|&(_, k)| k != 0).collect();
    t.sort();
    Affine { c, t }
}

/// `a + b` (b peut être nié via `s` = ±1).
pub fn add(a: &Affine, b: &Affine, s: i64) -> Affine {
    let mut t = a.t.clone();
    for (n, k) in &b.t {
        match t.iter_mut().find(|(m, _)| m == n) {
            Some(e) => e.1 += s * k,
            None => t.push((n.clone(), s * k)),
        }
    }
    aff(a.c + s * b.c, t)
}

/// `k * a` (a doit rester affine → k constant).
pub fn scale(a: &Affine, k: i64) -> Affine {
    aff(a.c * k, a.t.iter().map(|(n, c)| (n.clone(), c * k)).collect())
}

/// Expression → affine. `None` = non affine (appel, `*` de deux
/// non-constantes, etc.) — signalé « partiel » en amont.
pub fn affine(g: &Graph, i: NodeId, vars: &[String]) -> Option<Affine> {
    use NodeKind::*;
    match g.kind(i) {
        Int(n) => Some(aff(*n, vec![])),
        Ident(n) => {
            let mut n = n.clone();
            if let Some(v) = vars.iter().find(|v| **v == n) {
                n = v.clone();
            }
            Some(aff(0, vec![(n, 1)]))
        }
        Unary { op: 0, operand } => affine(g, *operand, vars).map(|a| scale(&a, -1)),
        Binary { op, lhs, rhs } => {
            let (l, r) = (affine(g, *lhs, vars)?, affine(g, *rhs, vars)?);
            match op {
                0 => Some(add(&l, &r, 1)),
                1 => Some(add(&l, &r, -1)),
                2 if l.t.is_empty() => Some(scale(&r, l.c)),
                2 if r.t.is_empty() => Some(scale(&l, r.c)),
                _ => None,
            }
        }
        _ => None,
    }
}

/// `range(a, b, s)` → borne affine ; 1 arg = `[0, a)`, 2 = `[a, b)`.
/// `step` doit être un `Int` (sinon nid non-polyédrique).
/// `vars` = variables des boucles englobantes (bornes affines
/// en i, j, … + paramètres symboliques).
pub fn range_bound(g: &Graph, iter: NodeId, vars: &[String]) -> Option<Bound> {
    let NodeKind::Call { func, args } = g.kind(iter) else { return None };
    if !matches!(g.kind(*func), NodeKind::Ident(n) if n == "range") {
        return None;
    }
    let (lo, hi, step) = match args.as_slice() {
        [h] => (NodeId::MAX, *h, 1),
        [l, h] => (*l, *h, 1),
        [l, h, s] => {
            let NodeKind::Int(step) = g.kind(*s) else { return None };
            (*l, *h, *step)
        }
        _ => return None,
    };
    if step == 0 {
        return None;
    }
    let lo = if lo == NodeId::MAX {
        aff(0, vec![])
    } else {
        affine(g, lo, vars)?
    };
    Some(Bound { lo, hi: affine(g, hi, vars)?, step })
}

/// `A[i]` lu / `A[i] = v` écrit → `Ref` (chaîne `A[i][j]` aplatie
/// en `subs = [i, j]`). `None` = pas une référence tableau.
pub fn ref_of(g: &Graph, s: NodeId, vars: &[String]) -> Option<Ref> {
    use NodeKind::*;
    let (mut obj, first, write) = match g.kind(s) {
        IndexAssign { target, index, .. } => (*target, Some(*index), true),
        Index { obj, index } => (*obj, Some(*index), false),
        _ => return None,
    };
    let mut subs = vec![first];
    // Remonte la chaîne `Index` : `A[i][j]` → subs [i, j].
    while let Index { obj: o, index } = g.kind(obj) {
        subs.push(Some(*index));
        obj = *o;
    }
    let NodeKind::Ident(arr) = g.kind(obj) else { return None };
    subs.reverse();
    Some(Ref {
        arr: arr.clone(),
        subs: subs.iter().map(|s| s.and_then(|i| affine(g, i, vars))).collect(),
        write,
    })
}

