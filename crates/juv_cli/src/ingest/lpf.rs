//! Fonctions Lua : `params` (`...` → star `_va`), `body_end`,
//! `fn_obj`, `func_stmt` — `function f`, `function t.a.b`,
//! `function t:m` (`self` injected, `t.m = m` after the `def`).

use super::jsj::{call, js, name, obj};
use super::jsl::T;
use super::lp::{block, P};
use juv_eval::json_parse::Json;

/// `(a, b, ...)` — args + star `_va` éventuel.
pub fn params(p: &mut P) -> Result<(Vec<String>, Option<String>), String> {
    p.op("(")?;
    let (mut a, mut star) = (vec![], None);
    p.nl();
    while !p.at_op(")") {
        if p.at_op("...") {
            p.i += 1;
            star = Some("_va".into());
        } else {
            let T::Id(n) = p.bump() else {
                return Err(juv_rt::terr!("parameter expected", "paramètre attendu"));
            };
            a.push(n);
        }
        p.nl();
        if !p.at_op(",") {
            break;
        }
        p.i += 1;
        p.nl();
    }
    p.op(")")?;
    Ok((a, star))
}

pub fn fn_obj(nm: &str, a: Vec<String>, st: Option<String>, b: Vec<Json>) -> Json {
    obj("Fn", &[("name", js(nm)),
        ("args", Json::Arr(a.iter().map(|x| js(x)).collect())),
        ("defs", Json::Arr(vec![])),
        ("star", st.map(|s| js(&s)).unwrap_or(Json::Null)),
        ("kw", Json::Null), ("body", Json::Arr(b)),
        ("decs", Json::Arr(vec![]))])
}

/// `args )` corps `end` → `(args, star, body)` ; `meth` → `self`.
pub fn body_end(
    p: &mut P,
    meth: bool,
) -> Result<(Vec<String>, Option<String>, Vec<Json>), String> {
    let (mut a, st) = params(p)?;
    if meth {
        a.insert(0, "self".into());
    }
    let b = block(p)?;
    if !p.kw("end") {
        return Err(juv_rt::terr!("`end` expected (function)", "`end` attendu (function)"));
    }
    p.i += 1;
    Ok((a, st, b))
}

/// `function f` / `function t.a.b` / `function t:m` (→ `self`).
pub fn func_stmt(p: &mut P) -> Result<Vec<Json>, String> {
    let T::Id(n) = p.bump() else { return Err(juv_rt::terr!("name expected", "nom attendu")) };
    // Segments du chemin : `t.a.b` → [t, a, b] ; `:m` → méthode.
    let mut segs = vec![n];
    let mut meth = false;
    loop {
        if p.at_op(".") {
            p.i += 1;
            let T::Id(n) = p.bump() else {
                return Err(juv_rt::terr!("ident expected", "ident attendu"));
            };
            segs.push(n);
        } else if p.at_op(":") {
            p.i += 1;
            let T::Id(m) = p.bump() else {
                return Err(juv_rt::terr!("method expected", "méthode attendue"));
            };
            segs.push(m);
            meth = true;
            break;
        } else {
            break;
        }
    }
    let (a, st, b) = body_end(p, meth)?;
    let last = segs.last().unwrap().clone();
    let f = fn_obj(&last, a, st, b);
    if segs.len() == 1 {
        return Ok(vec![f]);
    }
    // Receiver: `jget` chain over segments but the last.
    let mut recv = name(&segs[0]);
    for s in &segs[1..segs.len() - 1] {
        recv = call(name("jget"), vec![recv,
            obj("Const", &[("v", Json::Str(s.clone()))])]);
    }
    Ok(vec![f, obj("ExprStmt", &[("v",
        call(name("jset"), vec![recv,
            obj("Const", &[("v", Json::Str(last.clone()))]),
            name(&last)]))])])
}



