//! Garde anti-débordement des fns auto-récursives : le corps émis
//! est renommé `juvimpl_<n>` et `juv_<n>` devient un wrapper qui
//! compte la profondeur (`juv_d`, thread-local — pmap sûr) ;
//! dépassement → `juv_err=9` (plafond interpréteur : 5000).

use crate::c_name;
use crate::ty::Ty;
use juv_gsp::{Graph, NodeId};
use juv_gsp::NodeKind::*;

/// `id` contient-il un `Call` à `name` (scan récursif du sous-graphe).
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

/// Si `body` appelle `name` (récursion directe — mutuelle entre fns
/// cristallisées est couverte : chaque fn compte son propre cadre),
/// renvoie `w` renommé `juvimpl_<n>` + le wrapper compteur.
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
        "int64_t {}({wargs}){{if(++juv_d>5000){{juv_err=9;--juv_d;return 0;}}int64_t r={imp}({cargs});--juv_d;return r;}}\n",
        c_name(name)
    );
    w
}
