//! Anti-overflow guard for self-recursive fns: the emitted body
//! is renamed `juvimpl_<n>` and `juvf_<n>` becomes a wrapper that
//! counts depth (`juv_d`, thread-local — pmap-safe);
//! overflow → `juv_err=9` (interpreter ceiling: 5000).

use crate::c_name;
use crate::ty::Ty;
use juv_gsp::{Graph, NodeId};
use juv_gsp::NodeKind::*;

/// Does `id` contain a `Call` to `name` (recursive sub-graph scan).
fn hits_call(g: &Graph, id: NodeId, name: &str) -> bool {
    if let Call { func, .. } = g.kind(id) {
        if let Ident(n) = g.kind(*func) {
            if n == name {
                return true;
            }
        }
    }
    let mut hit = false;
    juv_gsp::children::map_children(g.kind(id), &mut |c| {
        if !hit {
            hit = hits_call(g, c, name);
        }
        c
    });
    hit
}

/// If `body` calls `name` (direct recursion), returns `w`
/// transformed: the fn renamed `juvimpl_<n>` carries the depth
/// guard AT ITS ENTRY (inc+test, dec via `cleanup` — covers
/// every `return`), and its self-calls call `juvimpl_<n>`
/// DIRECTLY (1 call layer per recursion instead of 2).
/// `juvf_<n>` remains as a simple relay for external callers.
pub(crate) fn wrap_if_rec(
    g: &Graph,
    name: &str,
    params: &[String],
    ptys: &[Ty],
    body: &[NodeId],
    arr: bool,
    mut w: String,
) -> String {
    if !body.iter().any(|s| hits_call(g, *s, name)) {
        return w;
    }
    let imp = format!("juvimpl_{name}");
    w = w.replacen(
        &format!("int64_t {}", c_name(name)),
        &format!("static int64_t {imp}"),
        1,
    );
    // Guard at the body head: counter + cleanup var that
    // decrements on every `return` of the emitted body.
    if let Some(open) = w.find('{') {
        w.insert_str(
            open + 1,
            concat!(
                "if(++juv_d>5000){juv_err=9;--juv_d;return 0;}",
                "int64_t __gd __attribute__((cleanup(juv_ddec)))=0;",
                "(void)__gd;"
            ),
        );
    }
    // Internal self-calls → `juvimpl_<n>` direct (zero wrapper).
    w = w.replace(
        &format!("{}(", c_name(name)),
        &format!("{imp}("),
    );
    let (wargs, cargs): (String, String) = if arr {
        ("int64_t* a".into(), "a".into())
    } else {
        (
            params
                .iter()
                .zip(ptys)
                .map(|(p, t)| match t {
                    Ty::Float => format!("int64_t _{p}"),
                    _ => format!("int64_t {p}"),
                })
                .collect::<Vec<_>>()
                .join(", "),
            params
                .iter()
                .zip(ptys)
                .map(|(p, t)| match t {
                    Ty::Float => format!("_{p}"),
                    _ => p.clone(),
                })
                .collect::<Vec<_>>()
                .join(", "),
        )
    };
    w += &format!(
        "int64_t {}({wargs}){{return {imp}({cargs});}}\n",
        c_name(name)
    );
    w
}
