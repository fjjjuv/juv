//! Primaires JS (`jse`) : littéraux, idents, `(e)`, `[l]`, `{o}`,
//! templates→FStr, `this`→`self`. Arrows/`new`: `jse5.rs`.

use super::jse::expr;
use super::jse5::{arrow, arrow_params, new_};
use super::jsj::{call, jn, js, name, obj, P};
use super::jsl::{Pt, T};
use juv_eval::json_parse::Json;

pub fn primary(p: &mut P) -> Result<Json, String> {
    p.nl();
    match p.peek().clone() {
        T::Num(n) => {
            p.i += 1;
            Ok(obj("Const", &[("v", jn(n))]))
        }
        T::Str(s) => {
            p.i += 1;
            Ok(obj("Const", &[("v", Json::Str(s))]))
        }
        T::Tpl(parts) => {
            p.i += 1;
            let mut vals = vec![];
            for pt in parts {
                match pt {
                    Pt::Tx(t) => vals.push(obj("Const", &[("v", Json::Str(
                        String::from_utf8_lossy(&t).into_owned(),
                    ))])),
                    Pt::Ex(toks) => {
                        let mut q = P { t: toks, i: 0, dp: 0, saw_nl: false, oc: 0,
                            im: vec![], gens: vec![], dir: p.dir.clone(),
                            exports: vec![], depth: p.depth,
                            wasync: p.wasync, defs: vec![], anon: 0 };
                        vals.push(obj("FV", &[("v", expr(&mut q)?)]));
                    }
                }
            }
            Ok(obj("FStr", &[("vals", Json::Arr(vals))]))
        }
        T::Id(n) => {
            if matches!(p.at(1), T::Op("=>")) {
                return arrow(p);
            }
            p.i += 1;
            match n.as_str() {
                "true" => Ok(obj("Const", &[("v", Json::Bool(true))])),
                "false" => Ok(obj("Const", &[("v", Json::Bool(false))])),
                "null" | "undefined" => Ok(obj("Const", &[("v", Json::Null)])),
                "NaN" => Ok(call(name("float"), vec![obj("Const", &[("v", js("nan"))])])),
                "Infinity" => Ok(call(name("float"), vec![obj("Const", &[("v", js("inf"))])])),
                "this" => Ok(name("self")),
                "new" => new_(p),
                "function" => {
                    Err(juv_rt::terr!("anonymous function v0 — 'let f = (a)=>{{}}'", "fonction anonyme v0 — 'let f = (a)=>{{}}'"))
                }
                _ => Ok(name(&n)),
            }
        }
        T::Re(pat, fl) => {
            p.i += 1;
            // `/pat/fl` → `jre_new("pat", "fl")` (dict-objet RegExp).
            let (p2, f2) = (obj("Const", &[("v", Json::Str(pat))]),
                obj("Const", &[("v", Json::Str(fl))]));
            Ok(call(name("jre_new"), vec![p2, f2]))
        }
        T::P(b'(') => {
            if arrow_params(p).is_some() {
                return arrow(p);
            }
            p.open(b'(')?;
            // `(a, b)` : opérateur virgule → `jseq` (`jse6`) —
            // opérandes `cexpr` (assign-walrus compris).
            let e = super::jse6::seq(p)?;
            p.close(b')')?;
            Ok(e)
        }
        T::P(b'[') => {
            p.open(b'[')?;
            let mut elts = vec![];
            while !p.at_p(b']') {
                if p.at_op("...") {
                    p.i += 1;
                    elts.push(obj("Star", &[("v", expr(p)?)]));
                } else {
                    elts.push(expr(p)?);
                }
                p.nl();
                if !p.at_op(",") {
                    break;
                }
                p.i += 1;
                p.nl();
            }
            p.close(b']')?;
            Ok(obj("List", &[("elts", Json::Arr(elts))]))
        }
        T::P(b'{') => object(p),
        t => Err(juv_rt::terr!("expression expected, got {t:?}", "expression attendue, vu {t:?}")),
    }
}

/// `{k: v, "k": v, x, ...o}` → Dict ; shorthand `x` → `{"x": x}` ;
/// `...o` → `null` key (the emitter folds into `dmerge(…)` — Python
/// `{**o}` goes through here too).
fn object(p: &mut P) -> Result<Json, String> {
    p.open(b'{')?;
    let (mut ks, mut vs) = (vec![], vec![]);
    while !p.at_p(b'}') {
        if p.at_op("...") {
            p.i += 1;
            ks.push(Json::Null);
            vs.push(expr(p)?);
        } else {
            let k = match p.bump() {
                T::Id(n) => n,
                T::Str(s) => s,
                T::Num(n) => return Err(juv_rt::terr!("numeric key {n} v0", "clé numérique {n} v0")),
                t => return Err(juv_rt::terr!("object key {t:?}", "clé objet {t:?}")),
            };
            p.nl();
            if p.at_op(":") {
                p.i += 1;
                p.nl();
                ks.push(obj("Const", &[("v", Json::Str(k))]));
                vs.push(expr(p)?);
            } else {
                ks.push(obj("Const", &[("v", Json::Str(k.clone()))]));
                vs.push(name(&k));
            }
        }
        p.nl();
        if !p.at_op(",") {
            break;
        }
        p.i += 1;
        p.nl();
    }
    p.close(b'}')?;
    Ok(obj("Dict", &[("ks", Json::Arr(ks)), ("vs", Json::Arr(vs))]))
}
