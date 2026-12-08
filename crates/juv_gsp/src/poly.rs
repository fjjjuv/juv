//! IR polyédrique (M8 — fondation GPU/T4) : extraction de nids
//! de boucles `for v in range(...)` à bornes **affines** depuis le
//! GSP, références tableau `A[subs]` et vecteurs de distance
//! (dépendances) pour la légalité de tuilage/parallélisation.
//!
//! Le domaine d'itération d'un nid = produit cartésien des bornes
//! affines ; les non-affines sont rapportés (nid « partiel »).

use crate::graph::Graph;
use crate::node::{NodeId, NodeKind};

/// Expression affine `c + Σ cᵢ·xᵢ` (termes triés par nom).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Affine {
    pub c: i64,
    pub t: Vec<(String, i64)>,
}

/// Borne affine d'une boucle : `lo <= v < hi`, pas `step`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Bound {
    pub lo: Affine,
    pub hi: Affine,
    pub step: i64,
}

/// Référence mémoire `A[s1][s2]…` — indices affines si connus.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Ref {
    pub arr: String,
    pub subs: Vec<Option<Affine>>,
    pub write: bool,
}

/// Nid de boucles : bornes + refs du corps propre (les nids
/// enfants portent leurs propres refs).
#[derive(Debug, Clone)]
pub struct Nest {
    pub var: String,
    /// None = itérateur non `range` affine → nid non-polyédrique.
    pub bound: Option<Bound>,
    pub refs: Vec<Ref>,
    pub inner: Vec<Nest>,
}

/// Dépendance : distance constante entre deux refs du même
/// tableau — `W[s]` puis `R[s+d]` (ou l'inverse selon `kind`).
#[derive(Debug, Clone)]
pub struct Dep {
    pub arr: String,
    /// "R→W" (flow), "W→R" (anti), "W→W" (output).
    pub kind: &'static str,
    /// Vecteur de distance, `None` = non constante (conservateur).
    pub dist: Option<Vec<i64>>,
}

/// Analyse un graphe : nids polyédriques + dépendances.
pub fn analyze(g: &Graph, root: NodeId) -> (Vec<Nest>, Vec<Dep>) {
    let mut nests = Vec::new();
    let mut vars = Vec::new();
    walk(g, root, &mut |g, s, v| {
        if let Some(n) = nest_of(g, s, v) {
            nests.push(n);
            false // le corps du nid est déjà traité
        } else {
            true
        }
    }, &mut vars);
    let deps = crate::poly3::deps_of(&nests);
    (nests, deps)
}

/// Visite récursive des nœuds ; `enter` rend false → ne descend
/// pas dans les enfants (les `For` coupent le nid parent).
fn walk(
    g: &Graph,
    i: NodeId,
    enter: &mut impl FnMut(&Graph, NodeId, &mut Vec<String>) -> bool,
    vars: &mut Vec<String>,
) {
    if enter(g, i, vars) {
        crate::children::map_children(g.kind(i), &mut |c| {
            walk(g, c, enter, vars);
            c
        });
    }
}

/// `for v in range(...) : body` → `Nest`.
fn nest_of(g: &Graph, s: NodeId, vars: &mut Vec<String>) -> Option<Nest> {
    let NodeKind::For { vars: vs, iter, body, .. } = g.kind(s) else {
        return None;
    };
    let var = vs.first().cloned()?;
    // Bornes avant push : `for i in range(i)` — le `i` de la
    // borne = variable englobante, pas la bouclée.
    let bound = if vs.len() == 1 {
        crate::poly2::range_bound(g, *iter, vars)
    } else {
        None
    };
    vars.push(var.clone());
    let mut nest = Nest { var, bound, refs: Vec::new(), inner: Vec::new() };
    for &b in body {
        body_walk(g, b, vars, &mut nest);
    }
    vars.pop();
    Some(nest)
}

/// Corps d'un nid : nids imbriqués + refs. Les `Index`/`IndexAssign`
/// descendent dans leurs **indices** seulement — la chaîne `obj`
/// fait partie de la même ref (sinon `A[i][j]` compterait `A[i]`).
fn body_walk(g: &Graph, s: NodeId, vars: &mut Vec<String>, nest: &mut Nest) {
    if let Some(n) = nest_of(g, s, vars) {
        nest.inner.push(n);
        return;
    }
    use NodeKind::*;
    match g.kind(s) {
        Index { .. } => {
            crate::poly2::ref_of(g, s, vars).map(|r| nest.refs.push(r));
            // Chaque indice de la chaîne, une fois (`A[B[i]][j]`
            // descend dans B[i] — pas dans l'ident A).
            let mut o = s;
            while let Index { obj, index } = g.kind(o) {
                body_walk(g, *index, vars, nest);
                o = *obj;
            }
        }
        IndexAssign { index, value, target } => {
            crate::poly2::ref_of(g, s, vars).map(|r| nest.refs.push(r));
            body_walk(g, *index, vars, nest);
            body_walk(g, *value, vars, nest);
            let mut o = *target;
            while let Index { obj, index } = g.kind(o) {
                body_walk(g, *index, vars, nest);
                o = *obj;
            }
        }
        _ => {
            crate::children::map_children(g.kind(s), &mut |c| {
                body_walk(g, c, vars, nest);
                c
            });
        }
    }
}
