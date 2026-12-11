//! `function` R (T3) → `Fn` : `name <- function(a, b=1, ...)`
//! ; `params` shared with `rrpe2::lambda` (anonymous).

use super::jsj::*;
use super::jsl::T;
use super::rrp::P;
use juv_eval::json_parse::Json;

/// `function(…)` after `name <-` — `p` on `function`.
/// `{…}` body or single stmt → named `Fn`.
pub fn func(p: &mut P, n: &str) -> Result<Json, String> {
    p.i += 1; // `function`
    let (args, defs, star) = params(p)?;
    let (body, _) = super::rrpb::body(p)?;
    Ok(fn_(n, args, defs, star, tailify(body)))
}

/// R = implicit return: the body's last `ExprStmt` → `Return`
/// (inside tail `if`/`while`/`for`/`try` too).
fn tailify(mut body: Vec<Json>) -> Vec<Json> {
    use super::pyexpr::{arr, get, tag};
    let last = match body.last() {
        Some(l) => l.clone(),
        None => return body,
    };
    if tag(&last) == "ExprStmt" {
        let v = get(&last, "v").cloned().unwrap_or(Json::Null);
        *body.last_mut().unwrap() =
            obj("Return", &[("v", v)]);
        return body;
    }
    let t = tag(&last);
    if t == "If" || t == "While" || t == "For" || t == "Try" {
        for f in ["body", "ore"] {
            let b = arr(&last, f).to_vec();
            let b2 = tailify(b);
            if let Json::Obj(m) = body.last_mut().unwrap() {
                m.insert(f.into(), Json::Arr(b2));
            }
        }
    }
    body
}

/// `(a, b=1, ..., c)` → (args, defs suffixe, star). `...` →
/// `*args`; `k = v` → default (v0: non-trailing ones
/// décalent — limitation doc `jlps3` identique).
pub fn params(p: &mut P) -> Result<(Vec<Json>, Vec<Json>, Json), String> {
    p.p(b'(')?;
    p.nl();
    let mut ps: Vec<(String, Option<Json>)> = vec![];
    let mut star = Json::Null;
    while !p.at_p(b')') {
        p.nl();
        if p.at_op("...") || p.kw("...") {
            p.i += 1;
            star = js("args");
        } else {
            let n = match p.bump() {
                T::Id(s) => s,
                T::Str(s) => s, // `"a b" = …` toléré
                t => return Err(juv_rt::terr!("param expected, got {t:?}", "param attendu, vu {t:?}")),
            };
            let d = if p.at_op("=") {
                p.i += 1;
                Some(super::rrpe::expr(p, 0)?)
            } else {
                None
            };
            ps.push((n, d));
        }
        p.nl();
        if !p.at_op(",") {
            break;
        }
        p.i += 1;
        p.nl();
    }
    p.p(b')')?;
    let args: Vec<Json> = ps.iter().map(|(n, _)| js(n)).collect();
    let defs: Vec<Json> = ps
        .iter()
        .skip_while(|(_, d)| d.is_none())
        .map(|(_, d)| {
            d.clone().unwrap_or(obj("Const", &[("v", Json::Null)]))
        })
        .collect();
    Ok((args, defs, star))
}

/// `Fn` — same template as `jlps3::fn_`.
fn fn_(n: &str, args: Vec<Json>, defs: Vec<Json>, star: Json, body: Vec<Json>) -> Json {
    obj("Fn", &[
        ("name", js(n)),
        ("args", Json::Arr(args)),
        ("defs", Json::Arr(defs)),
        ("star", star),
        ("kw", Json::Null),
        ("decs", Json::Arr(vec![])),
        ("body", Json::Arr(body)),
    ])
}
