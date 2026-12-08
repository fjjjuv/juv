//! Indexation R (T3) — extraite `rrpe3` (≤150) : `v[i]`/`v[[i]]`
//! → `lget` (1-base), `v[a:b]` → Slice `v[a-1:b]`, `m[i,j]` →
//! `lget` chaîné, `v[]` → `v`.

use super::jsj::*;
use super::rrp::P;
use juv_eval::json_parse::Json;

/// `v[i]`/`v[[i]]` → `lget` ; `v[i:j]` → `v[i-1:j]` (Slice) ;
/// `m[i, j]` → `lget(lget(m,i),j)` ; `m[i,]` → `lget(m,i)`.
pub(super) fn index(p: &mut P, e: Json, _dbl: bool) -> Result<Json, String> {
    let i0 = super::rrpe::expr(p, 0)?;
    p.nl();
    // `a:b` déjà avalé en `range(a,b+1)` par `infix` → Slice.
    if let Some((lo, hi)) = range_of(&i0) {
        let s = obj("Slice", &[("lo",
            bin(lo, "Sub", obj("Const", &[("v", jn(1.0))]))),
            ("hi", hi), ("st", Json::Null)]);
        let mut e = obj("Sub", &[("v", e), ("s", s)]);
        e = more_idx(p, e)?;
        close_idx(p)?;
        return Ok(e);
    }
    let mut e = call(name("lget"), vec![e, i0]);
    e = more_idx(p, e)?;
    close_idx(p)?;
    Ok(e)
}

/// `m[i, j, …]` — indices suivants → `lget` chaînés.
fn more_idx(p: &mut P, mut e: Json) -> Result<Json, String> {
    while p.at_op(",") {
        p.i += 1;
        p.nl();
        if p.at_p(b']') || p.at_op("]]") {
            break; // `m[i,]` — ligne entière
        }
        let j = super::rrpe::expr(p, 0)?;
        e = call(name("lget"), vec![e, j]);
        p.nl();
    }
    Ok(e)
}

/// `e` = `range(lo, hi)` (produit par `:`) → (lo, hi) où `hi`
/// est déjà la borne EXCLUSIVE du slice (`b` pour `a:b`).
fn range_of(e: &Json) -> Option<(Json, Json)> {
    use super::pyexpr::{arr, get, s, tag};
    if tag(e) != "Call" {
        return None;
    }
    let f = get(e, "f").unwrap_or(&Json::Null);
    if tag(f) != "Name" || s(f, "id") != "range" {
        return None;
    }
    let a = arr(e, "a");
    if a.len() != 2 {
        return None;
    }
    // `range(a, b+1)` (produit par `a:b`) → hi = b directement.
    let hi = &a[1];
    if tag(hi) == "BinOp" && s(hi, "op") == "Add" {
        let r = get(hi, "r").unwrap_or(&Json::Null);
        if tag(r) == "Const" {
            return Some((a[0].clone(),
                get(hi, "l").cloned().unwrap_or(hi.clone())));
        }
    }
    Some((a[0].clone(),
        bin(hi.clone(), "Sub", obj("Const", &[("v", jn(1.0))]))))
}

fn close_idx(p: &mut P) -> Result<(), String> {
    if p.at_op("]]") {
        p.i += 1;
        Ok(())
    } else {
        p.p(b']')
    }
}
