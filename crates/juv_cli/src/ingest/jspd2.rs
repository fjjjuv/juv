//! Patterns-objet JS (`{k, k: n, k = d, k: {…} = d, k: […]}`)
//! — liaisons `PB` + dépliage en `nom = get(v, …)` (défauts
//! triggered on `none` ≈ `undefined`).

use super::jse::expr;
use super::jsj::{assign, call, cmp, name, obj, P};
use super::jsl::T;
use juv_eval::json_parse::Json;

/// Object-pattern binding: `N(name, key, def?)`,
/// `O(binds, key, def?)` (sub-object), `L(tg, key, def?)`
/// (sub-list `{a: [x, y]}`), `R(name)` (`...r` rest).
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
            let T::Id(n) = p.bump() else { return Err(juv_rt::terr!("ident expected", "ident attendu")) };
            p.nl();
            v.push(PB::R(n));
        } else {
        let T::Id(k) = p.bump() else { return Err(juv_rt::terr!("key expected", "clé attendue")) };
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
                t => return Err(juv_rt::terr!("target expected, got {t:?}", "cible attendue, vu {t:?}")),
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
                PB::R(_) => return Err(juv_rt::terr!("rest `...r` without default", "rest `...r` sans défaut")),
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

/// `get(v, k)` — `d` = default value if the key is `none`
/// (JS `{k = d}` default, triggered on `undefined` ≈ `none`).
fn pick(v: &Json, k: &Json, d: &Option<Json>) -> Json {
    let g = call(name("jget"), vec![v.clone(), k.clone()]);
    match d {
        None => g,
        Some(d) => obj("IfExp", &[("test",
            cmp(g.clone(), "Is", obj("Const", &[("v", Json::Null)]))),
            ("b", d.clone()), ("o", g)]),
    }
}

/// Unfolds an object pattern's bindings into `name = get(v, …)`.
pub(super) fn expand_obj(v: Json, bs: &[PB]) -> Vec<Json> {
    // Keys bound at this level — the `...r` rest excludes them.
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
