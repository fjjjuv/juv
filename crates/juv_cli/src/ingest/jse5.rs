//! Flèches et `new` (`jse`) : `x => e`/`(a,b) => e` → Lambda ;
//! `=> {…}` hors `let f =` → refus (`jsp::decl` émet un `Fn`).
//! Défauts en lambda : refus (Lambda n'a pas de `defs` en
//! AST-Python — `let f =` émet un vrai `Fn`). `new C(a)` → `C(a)` ;
//! `new Array(n)` → `[0]*n`, `new Array(a,…)` → `[a,…]`.

use super::jse::expr;
use super::jse4::primary;
use super::jsj::{bin, call, jn, js, obj, P};
use super::jsl::T;
use juv_eval::json_parse::Json;

/// Paramètres d'une flèche `(a, b=1, ...r)` — `None` = parenthèse
/// ordinaire (ne consomme rien). Retourne `(args, defs, star, i')`
/// où `i'` pointe après `=>`.
pub fn arrow_params(p: &P) -> Option<(Vec<String>, Vec<Json>, Option<String>, usize)> {
    let mut q = p.clone();
    q.p(b'(').ok()?;
    q.nl();
    let (mut args, mut defs, mut star) = (vec![], vec![], None);
    // `() =>` — zéro paramètre : saute la boucle directement.
    if !q.at_p(b')') {
        loop {
            if q.at_op("...") {
                q.i += 1;
                let T::Id(n) = q.bump() else { return None };
                star = Some(n);
                q.nl();
                break;
            }
            let T::Id(n) = q.peek().clone() else { return None };
            q.i += 1;
            args.push(n);
            q.nl();
            if q.at_op("=") {
                q.i += 1;
                q.nl();
                let Ok(d) = expr(&mut q) else { return None };
                defs.push(d);
                q.nl();
            }
            if q.at_op(",") {
                q.i += 1;
                q.nl();
                continue;
            }
            break;
        }
    }
    if !q.at_p(b')') || !matches!(q.at(1), T::Op("=>")) {
        return None;
    }
    Some((args, defs, star, q.i + 2))
}

/// Corps d'une flèche → Lambda ; `{` → erreur v0.
fn lambda(p: &mut P, args: Vec<String>, defs: &[Json]) -> Result<Json, String> {
    if p.at_p(b'{') {
        return Err("flèche à bloc hors 'let f =' v0".into());
    }
    if !defs.is_empty() {
        return Err("défauts en lambda v0 — utiliser 'let f ='".into());
    }
    let v = expr(p)?;
    Ok(obj(
        "Lambda",
        &[("args", Json::Arr(args.iter().map(|a| js(a)).collect())), ("v", v)],
    ))
}

/// `x => e` et `(a,b) => e` — appelé quand `=>` est confirmé.
pub fn arrow(p: &mut P) -> Result<Json, String> {
    if let T::Id(n) = p.peek().clone() {
        if matches!(p.at(1), T::Op("=>")) {
            p.i += 2;
            p.nl();
            return lambda(p, vec![n], &[]);
        }
    }
    let Some((args, defs, _, ni)) = arrow_params(p) else {
        return Err("flèche attendue".into());
    };
    p.i = ni;
    p.nl();
    lambda(p, args, &defs)
}

/// `new C(a)` → `C(a)` ; `new Array` : `()` → `[]`, `(n)` →
/// `[0]*n`, `(a,…)` → `[a,…]` ; `new C` nu → `C` (sans parenthèses).
/// `new` est déjà consommé par le dispatch `jse4`.
pub fn new_(p: &mut P) -> Result<Json, String> {
    let c = primary(p)?;
    if p.at_p(b'(') {
        p.open(b'(')?;
        let mut a = vec![];
        while !p.at_p(b')') {
            a.push(expr(p)?);
            p.nl();
            if !p.at_op(",") {
                break;
            }
            p.i += 1;
            p.nl();
        }
        p.close(b')')?;
        if super::pyexpr::tag(&c) == "Name" {
            match super::pyexpr::s(&c, "id") {
                "Array" => return Ok(match a.len() {
                    0 => obj("List", &[("elts", Json::Arr(vec![]))]),
                    1 => {
                        let z = obj("Const", &[("v", jn(0.0))]);
                        let l = obj("List", &[("elts", Json::Arr(vec![z]))]);
                        bin(l, "Mult", a.pop().unwrap())
                    }
                    _ => obj("List", &[("elts", Json::Arr(a))]),
                }),
                // `new Map()` → `{}` ; `new Map([[k,v],…])` →
                // `{p[0]: p[1] for p in …}` (DComp).
                "Map" if a.is_empty() => return Ok(obj("Dict",
                    &[("ks", Json::Arr(vec![])), ("vs", Json::Arr(vec![]))])),
                "Map" => {
                    let kv = |i: usize| obj("Sub",
                        &[("v", super::jsj::name("_mp")),
                            ("s", obj("Const", &[("v", jn(i as f64))]))]);
                    let g = Json::Arr(vec![super::jsj::name("_mp"),
                        a[0].clone(), Json::Arr(vec![])]);
                    return Ok(obj("DComp", &[("k", kv(0)), ("v", kv(1)),
                        ("gs", Json::Arr(vec![g]))]));
                }
                // `new Set(l)` → `set(l)` ; nu → `set()`.
                "Set" => return Ok(super::jsj::call(
                    super::jsj::name("set"), a)),
                _ => {}
            }
        }
        return Ok(call(c, a));
    }
    Ok(c)
}
