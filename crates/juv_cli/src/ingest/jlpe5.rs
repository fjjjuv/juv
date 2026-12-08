//! Helpers appels/indices Julia (T3) — `name_of` (résolution
//! `jget`→méthode), `arg` (`k=>v` → Pair), `index_expr`
//! (`end` → `len(recv)`) — extraits `jlpe` (≤150).

use super::jlp::P;
use super::jsj::*;
use juv_eval::json_parse::Json;

/// Nom d'appel : `Name` direct ; `jget(recv,"m")` → méthode
/// (`s.reverse!()` → nom brut `reverse!` — v0 : pas de self).
pub fn name_of(e: &Json) -> String {
    use super::pyexpr::{s, tag};
    if tag(e) == "Name" {
        return s(e, "id").to_string();
    }
    if tag(e) == "Call" {
        let f = super::pyexpr::get(e, "f").unwrap_or(&Json::Null);
        if s(f, "id") == "jget" {
            if let Some(Json::Str(m)) = super::pyexpr::arr(e, "a").get(1)
                .and_then(|a| super::pyexpr::get(a, "v"))
            {
                return m.clone();
            }
        }
    }
    "_call".into()
}

/// Argument d'appel : `k => v` → nœud `Pair` (Dict), sinon expr.
/// (`k = v` kwarg : le `=` reste un stmt-niveau — v0.)
pub fn arg(p: &mut P) -> Result<Json, String> {
    let k = super::jlpe::expr(p, 0)?;
    if p.at_op("=>") {
        p.i += 1;
        let v = super::jlpe::expr(p, 0)?;
        return Ok(obj("Pair", &[("k", k), ("v", v)]));
    }
    Ok(k)
}

/// Indice `[e]` : `end` → `len(recv)` via `__end` substitué
/// post-parse (`atom` l'a émis `Name("__end")`).
pub fn index_expr(p: &mut P, recv: &Json) -> Result<Json, String> {
    let i = super::jlpe::expr(p, 0)?;
    Ok(subst_end(i, recv))
}

/// `idx` = `range(a,b+1)`/`range(a,b+1,s)` (produit par `a:b`) →
/// `recv[(a-1):b(:s)]` (Slice) — sinon `None` (→ `lget`).
pub fn slice_of(recv: &Json, idx: &Json) -> Option<Json> {
    use super::pyexpr::{arr, get, s, tag};
    if tag(idx) != "Call" {
        return None;
    }
    let f = get(idx, "f").unwrap_or(&Json::Null);
    if tag(f) != "Name" || s(f, "id") != "range" {
        return None;
    }
    let a = arr(idx, "a");
    if a.len() != 2 && a.len() != 3 {
        return None;
    }
    let one = || obj("Const", &[("v", jn(1.0))]);
    let lo = bin(a[0].clone(), "Sub", one());
    // `range(a, b+1[, s])` — défait le `+1` pour la borne excl.
    let hi = unadd1(&a[1])
        .unwrap_or_else(|| bin(a[1].clone(), "Sub", one()));
    let st = a.get(2).cloned().unwrap_or(Json::Null);
    Some(obj("Sub", &[("v", recv.clone()), ("s",
        obj("Slice", &[("lo", lo), ("hi", hi), ("st", st)]))]))
}

/// `bin(e, Add, 1)` → `e` (le `+1` injecté par `range3`).
fn unadd1(e: &Json) -> Option<Json> {
    use super::pyexpr::{get, s, tag};
    if tag(e) != "BinOp" || s(e, "op") != "Add" {
        return None;
    }
    let r = get(e, "r").unwrap_or(&Json::Null);
    if tag(r) == "Const" {
        return get(e, "l").cloned();
    }
    None
}

/// `__end` → `len(recv)` dans tout sous-arbre Json.
fn subst_end(j: Json, recv: &Json) -> Json {
    use super::pyexpr::{s, tag};
    let mut j2 = j.clone();
    if let Json::Obj(m) = &mut j2 {
        for v in m.values_mut() {
            *v = subst_end(v.clone(), recv);
        }
    }
    if tag(&j2) == "Name" && s(&j2, "id") == "__end" {
        return call(name("len"), vec![recv.clone()]);
    }
    j2
}
