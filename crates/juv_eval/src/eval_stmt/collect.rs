//! Fn table + resolve map + globals registration.

use super::*;

/// Globally visible FnDefs: those listed directly in a
/// Module node (not class methods, which live in the class
/// env, nor nested defs, bound at execution).
pub(crate) fn top_level_fns(g: &Graph) -> std::collections::HashSet<NodeId> {
    let mut s = std::collections::HashSet::new();
    for i in 0..g.len() {
        if let NodeKind::Module(stmts) = g.kind(i as NodeId) {
            for &t in stmts {
                if matches!(g.kind(t), NodeKind::FnDef { .. }) {
                    s.insert(t);
                }
            }
        }
    }
    s
}

/// name → value map for top-level fns and builtins: lock-free
/// lookups during parallel evaluation (avoids contention on
/// the global scope — each thread reads the frozen map).
pub(crate) fn build_resolve(
    g: &Graph,
    fns: &[FnDef],
) -> std::collections::HashMap<String, Value> {
    let top = top_level_fns(g);
    let mut m = std::collections::HashMap::new();
    // Builtins first: a user `def` shadows the builtin
    for b in juv_rt::BUILTINS {
        m.insert(b.to_string(), Value::Builtin(b));
    }
    for (i, f) in fns.iter().enumerate() {
        if top.contains(&f.node) {
            m.insert(f.name.clone(), Value::Func(i as u32));
        }
    }
    m
}

/// Pass 1: extracts all FnDefs from the graph into the table.
pub(crate) fn collect_fns(g: &Graph) -> Vec<FnDef> {
    collect_fns_pub(g)
}

/// Public version for `Session` (REPL).
pub(crate) fn collect_fns_pub(g: &Graph) -> Vec<FnDef> {
    let mut fns = Vec::new();
    for i in 0..g.len() {
        if let NodeKind::FnDef { name, params, defaults, star, kw, decorators, body } =
            g.kind(i as NodeId)
        {
            fns.push(FnDef {
                node: i as NodeId,
                name: name.clone(),
                params: params.clone(),
                defaults: Arc::from(defaults.as_slice()),
                star: star.clone(),
                kw: kw.clone(),
                body: Arc::from(body.as_slice()),
                gen: contains_yield(g, body),
                static_: decorators.iter().any(|d| {
                    matches!(g.kind(*d), NodeKind::Ident(n) if n == "static")
                }),
            });
        }
    }
    fns
}

/// Does the body contain a `yield`? DFS on the DAG (hash-consed →
/// subgraphs are shared: a visited set is required).
pub(crate) fn contains_yield(g: &Graph, ids: &[NodeId]) -> bool {
    fn visit(g: &Graph, id: NodeId, seen: &mut std::collections::HashSet<NodeId>) -> bool {
        if !seen.insert(id) {
            return false;
        }
        if matches!(g.kind(id), NodeKind::Yield(_)) {
            return true;
        }
        // Function boundaries: a yield in a nested fn/class/lambda
        // belongs to IT, not to this function.
        if matches!(
            g.kind(id),
            NodeKind::FnDef { .. } | NodeKind::Class { .. } | NodeKind::Lambda { .. }
        ) {
            return false;
        }
        let mut kids = Vec::new();
        // map_children en collecteur d'enfants (identité → rien remappé)
        juv_gsp::children::map_children(g.kind(id), &mut |c| {
            kids.push(c);
            c
        });
        kids.iter().any(|&k| visit(g, k, seen))
    }
    let mut seen = std::collections::HashSet::new();
    ids.iter().any(|&id| visit(g, id, &mut seen))
}

/// Index of a fn in ctx.fns BY FnDef NODE — name resolution
/// (resolve map) isn't enough: class methods and fns of different
/// modules share names (`init`, `f`).
pub(crate) fn fn_index_of(ctx: &Ctx, node: NodeId) -> Option<u32> {
    ctx.fns.iter().position(|f| f.node == node).map(|i| i as u32)
}

/// Binds top-level fns and builtins in the global scope.
pub(crate) fn register_fn_values(env: &Env, g: &Graph, fns: &[FnDef]) {
    // Builtins first: a user `def` shadows the builtin.
    // Don't overwrite: a user shadow (`def find`) must
    // survive session re-evaluations.
    for b in BUILTINS {
        if env.get(b).is_none() {
            env.set(b, Value::Builtin(b));
        }
    }
    let top = top_level_fns(g);
    for (i, f) in fns.iter().enumerate() {
        if top.contains(&f.node) {
            // Don't overwrite an already-bound name: in a session,
            // the `def` may have been executed then decorated/replaced
            // ne sert qu'au hissage (forward refs).
            if env.get(&f.name).is_none() {
                env.set(&f.name, Value::Func(i as u32));
            }
        }
    }
}
