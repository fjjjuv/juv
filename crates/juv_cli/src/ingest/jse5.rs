//! Arrows and `new` (`jse`): `x => e`/`(a,b) => e` → Lambda;
//! `=> {…}` outside `let f =` → refused (`jsp::decl` emits an `Fn`).
//! Defaults in a lambda: refused (Lambda has no `defs` in
//! Python AST — `let f =` emits a real `Fn`). `new C(a)` → `C(a)`;
//! `new Array(n)` → `[0]*n`, `new Array(a,…)` → `[a,…]`.

use super::jse::expr;
use super::jse4::primary;
use super::jsj::{call, js, obj, P};
use super::jsl::T;
use juv_eval::json_parse::Json;

/// Params of an arrow `(a, b=1, ...r)` — `None` = paren
/// ordinaire (ne consomme rien). Retourne `(args, defs, star, i')`
/// where `i'` points after `=>`.
pub fn arrow_params(p: &P) -> Option<(Vec<String>, Vec<Json>, Option<String>, usize)> {
    let mut q = p.clone();
    q.p(b'(').ok()?;
    q.nl();
    let (mut args, mut defs, mut star) = (vec![], vec![], None);
    // `() =>` — zero params: skip the loop outright.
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

/// Arrow body → Lambda; `{ stmts }` (B27) → `def _fa{N}` hissée
/// en `p.defs` + référence nommée ; un seul `return e` → `Lambda`
/// direct (juv lambda = 1 expression).
fn lambda(p: &mut P, args: Vec<String>, defs: &[Json],
    star: Option<String>) -> Result<Json, String> {
    if p.at_p(b'{') {
        p.anon += 1;
        let nm = format!("_fa{}", p.anon);
        let f = super::jsp2::fn_named(&nm, args.clone(),
            defs.to_vec(), star, p)?;
        // Repli en Lambda quand le corps est `return e` unique.
        if let Some(b) = super::pyexpr::get(&f, "body") {
            if let Json::Arr(bs) = b {
                if let [one] = bs.as_slice() {
                    if super::pyexpr::tag(one) == "Return" {
                        let v = super::pyexpr::get(one, "v").cloned()
                            .unwrap_or(Json::Null);
                        return Ok(obj("Lambda", &[("args", Json::Arr(
                            args.iter().map(|a| js(a)).collect())),
                            ("v", v)]));
                    }
                }
            }
        }
        p.defs.push(f);
        return Ok(super::jsj::name(&nm));
    }
    if !defs.is_empty() {
        return Err(juv_rt::terr!("defaults in lambda v0 — use 'let f ='", "défauts en lambda v0 — utiliser 'let f ='"));
    }
    let v = expr(p)?;
    Ok(obj(
        "Lambda",
        &[("args", Json::Arr(args.iter().map(|a| js(a)).collect())), ("v", v)],
    ))
}

/// `x => e` and `(a,b) => e` — called once `=>` is confirmed.
pub fn arrow(p: &mut P) -> Result<Json, String> {
    if let T::Id(n) = p.peek().clone() {
        if matches!(p.at(1), T::Op("=>")) {
            p.i += 2;
            p.nl();
            return lambda(p, vec![n], &[], None);
        }
    }
    let Some((args, defs, star, ni)) = arrow_params(p) else {
        return Err(juv_rt::terr!("arrow expected", "flèche attendue"));
    };
    p.i = ni;
    p.nl();
    lambda(p, args, &defs, star)
}

/// `new C(a)` → `C(a)` ; `new Array` : `()` → `[]`, `(n)` →
/// `[0]*n`, `(a,…)` → `[a,…]`; bare `new C` → `C` (no parens).
/// `new` already consumed by the `jse4` dispatch.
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
                "Array" => return Ok(super::jsm3::arr_lit(a)),
                // `new Map()` → `{}` ; `new Map([[k,v],…])` →
                // `{p[0]: p[1] for p in …}` (DComp).
                "Map" if a.is_empty() => return Ok(obj("Dict",
                    &[("ks", Json::Arr(vec![])), ("vs", Json::Arr(vec![]))])),
                "Map" => return Ok(super::jsm3::dcomp(a[0].clone())),
                // `new Date(…)` → timestamp (no date type in
                // Juv — reasonable bridge for `Date.now()`).
                "Date" => return Ok(super::jsj::call(
                    super::jsj::name("now"), vec![])),
                // `new Set(l)` → `set(l)` ; nu → `set()`.
                "Set" => return Ok(super::jsj::call(
                    super::jsj::name("set"), a)),
                // `new RegExp(p, fl)` → dict-objet `jre_new`.
                "RegExp" => return Ok(super::jsj::call(
                    super::jsj::name("jre_new"), a)),
                _ => {}
            }
        }
        return Ok(call(c, a));
    }
    Ok(c)
}
