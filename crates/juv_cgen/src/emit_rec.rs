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

/// Si `body` appelle `name` (récursion directe), renvoie `w`
/// transformé : la fn renommée `juvimpl_<n>` porte la garde de
/// profondeur À SON ENTRÉE (inc+test, dec via `cleanup` — couvre
/// tous les `return`), et ses auto-appels appellent `juvimpl_<n>`
/// DIRECTEMENT (1 couche d'appel par récursion au lieu de 2).
/// `juv_<n>` reste comme simple relais pour les appelants externes.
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
    // Garde en tête du corps : compteur + var cleanup qui
    // décrémente à tout `return` du corps émis.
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
    // Auto-appels internes → `juvimpl_<n>` direct (zéro wrapper).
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
