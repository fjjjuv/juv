//! Patterns-objet JS (`{k, k: n, k = d, k: {…} = d, k: […]}`)
//! — liaisons `PB` + dépliage en `nom = get(v, …)` (défauts
//! déclenchés sur `none` ≈ `undefined`).

use super::jse::expr;
use super::jsj::{assign, call, cmp, name, obj, P};
use super::jsl::T;
use juv_eval::json_parse::Json;

/// Liaison d'un pattern objet : `N(nom, clé, déf?)`,
/// `O(binds, clé, déf?)` (sous-objet), `L(tg, clé, déf?)`
/// (sous-liste `{a: [x, y]}`), `R(nom)` (rest `...r`).
pub(super) enum PB {
    N(String, Json, Option<Json>),
    O(Vec<PB>, Json, Option<Json>),
    L(Json, Json, Option<Json>),
    R(String),
}

/// `{k, k: n, k = d, k: {…} = d, k: […]}` → liaisons.
pub(super) fn pattern_obj(p: &mut P) -> Result<Vec<PB>, String> {
    p.open(b'{')?;
    let mut v = vec![];
    while !p.at_p(b'}') {
        if p.at_op("...") {
            p.i += 1;
            let T::Id(n) = p.bump() else { return Err("ident attendu".into()) };
            p.nl();
            v.push(PB::R(n));
        } else {
        let T::Id(k) = p.bump() else { return Err("clé attendue".into()) };
        p.nl();
        let key = || obj("Const", &[("v", Json::Str(k.clone()))]);
        let mut b = if p.at_op(":") {
            p.i += 1;
            p.nl();
            match p.peek().clone() {
                T::Id(n) => {
                    p.i += 1;
                    PB::N(n, key(), None)
                }
                T::P(b'{') => PB::O(pattern_obj(p)?, key(), None),
                T::P(b'[') => PB::L(super::jspd::pattern_list(p)?, key(), None),
                t => return Err(format!("cible attendue, vu {t:?}")),
            }
        } else {
            PB::N(k.clone(), key(), None)
        };
        if p.at_op("=") {
            p.i += 1;
            p.nl();
            let d = expr(p)?;
            match &mut b {
                PB::N(_, _, e) | PB::O(_, _, e) | PB::L(_, _, e) => *e = Some(d),
                PB::R(_) => return Err("rest `...r` sans défaut".into()),
            }
        }
        v.push(b);
        }
        if !p.at_op(",") {
            break;
        }
        p.i += 1;
        p.nl();
    }
    p.close(b'}')?;
    Ok(v)
}

/// `get(v, k)` — `d` = valeur par défaut si la clé vaut `none`
/// (défaut JS `{k = d}`, déclenché sur `undefined` ≈ `none`).
fn pick(v: &Json, k: &Json, d: &Option<Json>) -> Json {
    let g = call(name("jget"), vec![v.clone(), k.clone()]);
    match d {
        None => g,
        Some(d) => obj("IfExp", &[("test",
            cmp(g.clone(), "Is", obj("Const", &[("v", Json::Null)]))),
            ("b", d.clone()), ("o", g)]),
    }
}

/// Déplie les liaisons d'un pattern objet en `nom = get(v, …)`.
pub(super) fn expand_obj(v: Json, bs: &[PB]) -> Vec<Json> {
    // Clés liées à ce niveau — le rest `...r` les exclut.
    let keys: Vec<Json> = bs
        .iter()
        .filter_map(|b| match b {
            PB::R(_) => None,
            PB::N(_, k, _) | PB::O(_, k, _) | PB::L(_, k, _) => Some(k.clone()),
        })
        .collect();
    let mut out = vec![];
    for b in bs {
        match b {
            PB::N(nm, k, d) => out.push(assign(name(nm), pick(&v, k, d))),
            PB::L(tg, k, d) => out.push(assign(tg.clone(), pick(&v, k, d))),
            PB::O(inner, k, d) => out.extend(expand_obj(pick(&v, k, d), inner)),
            PB::R(nm) => out.push(assign(name(nm),
                call(name("jrest"), vec![v.clone(),
                    obj("List", &[("elts", Json::Arr(keys.clone()))])]))),
        }
    }
    out
}
