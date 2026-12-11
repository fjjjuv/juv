//! Polyhedral IR (M8 — GPU/T4 foundation): extraction of `for v in
//! range(...)` loop nests with **affine** bounds from the GSP,
//! `A[subs]` array references and distance vectors (dependences)
//! for tiling/parallelization legality.
//!
//! A nest's iteration domain = cartesian product of the affine
//! bounds; non-affine ones are reported ("partial" nest).

use crate::graph::Graph;
use crate::node::{NodeId, NodeKind};

/// Affine expression `c + Σ cᵢ·xᵢ` (terms sorted by name).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Affine {
    pub c: i64,
    pub t: Vec<(String, i64)>,
}

/// Affine loop bound: `lo <= v < hi`, step `step`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Bound {
    pub lo: Affine,
    pub hi: Affine,
    pub step: i64,
}

/// Memory reference `A[s1][s2]…` — affine subscripts when known.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Ref {
    pub arr: String,
    pub subs: Vec<Option<Affine>>,
    pub write: bool,
}

/// Loop nest: bounds + refs of the own body (child nests carry
/// their own refs).
#[derive(Debug, Clone)]
pub struct Nest {
    pub var: String,
    /// None = non-affine `range` iterator → non-polyhedral nest.
    pub bound: Option<Bound>,
    pub refs: Vec<Ref>,
    pub inner: Vec<Nest>,
}

/// Dependence: constant distance between two refs of the same
/// array — `W[s]` then `R[s+d]` (or the reverse per `kind`).
#[derive(Debug, Clone)]
pub struct Dep {
    pub arr: String,
    /// "R→W" (flow), "W→R" (anti), "W→W" (output).
    pub kind: &'static str,
    /// Distance vector, `None` = non-constant (conservative).
    pub dist: Option<Vec<i64>>,
}

/// Analyzes a graph: polyhedral nests + dependences.
pub fn analyze(g: &Graph, root: NodeId) -> (Vec<Nest>, Vec<Dep>) {
    let mut nests = Vec::new();
    let mut vars = Vec::new();
    walk(g, root, &mut |g, s, v| {
        if let Some(n) = nest_of(g, s, v) {
            nests.push(n);
            false // the nest's body is already handled
        } else {
            true
        }
    }, &mut vars);
    let deps = crate::poly3::deps_of(&nests);
    (nests, deps)
}

/// Recursive node visit; `enter` returning false → does not
/// descend into children (`For`s cut the parent nest).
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
    // Bounds before push: `for i in range(i)` — the bound's `i` is
    // the enclosing variable, not the loop one.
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

/// Nest body: nested nests + refs. `Index`/`IndexAssign` descend
/// into their **subscripts** only — the `obj` chain is part of the
/// same ref (otherwise `A[i][j]` would also count `A[i]`).
fn body_walk(g: &Graph, s: NodeId, vars: &mut Vec<String>, nest: &mut Nest) {
    if let Some(n) = nest_of(g, s, vars) {
        nest.inner.push(n);
        return;
    }
    use NodeKind::*;
    match g.kind(s) {
        Index { .. } => {
            crate::poly2::ref_of(g, s, vars).map(|r| nest.refs.push(r));
            // Each subscript of the chain, once (`A[B[i]][j]`
            // descends into B[i] — not into the ident A).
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
