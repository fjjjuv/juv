//! `let [mut] pat [: T] [= e] ;` → `Assign`. `pat` : `x`,
//! `mut x`, `ref x`, `_`, `(a,b)`/`[a,b]` (déstructurés via
//! `_d` temporaire + `Sub`), `N{..}`/`N(..)` refusés v0.
//! `let` without init → `none`. `let else` refused.

use super::jsj::{assign, name, obj};
use super::jsl::T;
use super::rc::P;
use juv_eval::json_parse::Json;

/// Simple pattern → list of bound names or destructuring.
/// Returns (simple target or None, names ordered for tuples).
fn pat(p: &mut P) -> Result<(Option<String>, Option<Vec<String>>), String> {
    p.nl();
    for k in ["mut", "ref"] {
        if p.kw(k) {
            p.i += 1;
            p.nl();
        }
    }
    match p.peek().clone() {
        T::Id(n) if !n.starts_with('\'') => {
            p.i += 1;
            Ok((Some(n), None))
        }
        T::P(c) if c == b'(' || c == b'[' => {
            let close = if c == b'(' { b')' } else { b']' };
            p.i += 1;
            let mut ns = vec![];
            while !p.at_p(close) {
                p.nl();
                match p.bump() {
                    T::Id(n) if !n.starts_with('\'') => ns.push(n),
                    t => {
                        return Err(juv_rt::terr!(
                            "destructured pattern: ident expected, got {t:?}", "pattern déstructuré : ident attendu, vu {t:?}"
                        ))
                    }
                }
                p.nl();
                if p.at_op(",") {
                    p.i += 1;
                } else {
                    break;
                }
            }
            p.p(close)?;
            Ok((None, Some(ns)))
        }
        t => Err(juv_rt::terr!("pattern `let` not supported : {t:?}", "pattern `let` non supporté : {t:?}")),
    }
}

/// `let pat [: T] = e ;` → Assign(s).
pub fn let_(p: &mut P) -> Result<Vec<Json>, String> {
    p.i += 1; // `let`
    let (one, tup) = pat(p)?;
    p.nl();
    let mut ann: Option<String> = None;
    if p.at_op(":") {
        p.i += 1;
        if let T::Id(t) = p.peek() {
            ann = Some(t.clone());
        }
        super::rct::skip_ty(p)?;
    }
    let v = if p.at_op("=") {
        p.i += 1;
        super::rce::expr(p)?
    } else {
        if p.kw("else") {
            return Err(juv_rt::terr!("`let…else` not supported (v0)", "`let…else` non supporté (v0)"));
        }
        obj("Const", &[("v", Json::Null)])
    };
    p.semi();
    if let Some(n) = one {
        ty_record(p, &n, &ann, &v);
        return Ok(vec![assign(name(&n), v)]);
    }
    // déstructuration : `_d = v ; n0 = _d[0] ; …`
    let t = p.fresh();
    let mut out = vec![assign(name(&t), v)];
    for (k, n) in tup.unwrap_or_default().into_iter().enumerate() {
        out.push(assign(
            name(&n),
            obj("Sub", &[("v", name(&t)),
                ("s", super::rlx::jnc(k as f64))]),
        ));
    }
    Ok(out)
}

/// `let n [: T] = v` → `p.tys[n]` if `T` or `v`'s callee
/// (`N(…)` / `N::m(…)`) designates a known struct.
fn ty_record(p: &mut P, n: &str, ann: &Option<String>, v: &Json) {
    let mut ty = ann.clone().filter(|t| {
        p.structs.contains_key(t) || p.smeths.contains_key(t)
    });
    if ty.is_none() && super::pyexpr::tag(v) == "Call" {
        use super::pyexpr::{get, s, tag};
        let f = get(v, "f").cloned().unwrap_or(Json::Null);
        let cand = match tag(&f) {
            "Name" => Some(s(&f, "id").to_string()),
            "Attr" => get(&f, "v")
                .filter(|r| tag(r) == "Name")
                .map(|r| s(r, "id").to_string()),
            _ => None,
        };
        ty = cand.filter(|t| p.structs.contains_key(t));
    }
    if let Some(t) = ty {
        p.tys.insert(n.to_string(), t);
    }
}
