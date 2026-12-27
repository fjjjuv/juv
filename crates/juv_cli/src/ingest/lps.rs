//! Statements Lua : `local`, `if`/`elseif`/`else`. Boucles →
//! `lps2` ; assign/expr → `lps3` ; fns → `lpf` (`body_end`,
//! `fn_obj`, `func_stmt`).

use super::jsj::{name, obj};
use super::jsl::T;
use super::lp::{block, P};
use juv_eval::json_parse::Json;

fn iff(test: Json, body: Vec<Json>, ore: Vec<Json>) -> Json {
    obj("If", &[("test", test), ("body", Json::Arr(body)),
        ("ore", Json::Arr(ore))])
}

/// `local function f` → `def f` ; `local a, b [= e, …]` → Assign.
pub fn local(p: &mut P) -> Result<Vec<Json>, String> {
    if p.kw("function") {
        p.i += 1;
        let T::Id(n) = p.bump() else { return Err(juv_rt::terr!("name expected", "nom attendu")) };
        let (a, st, b) = super::lpf::body_end(p, false)?;
        return Ok(vec![super::lpf::fn_obj(&n, a, st, b)]);
    }
    let mut tgs = vec![];
    let mut names = vec![];
    loop {
        let T::Id(n) = p.bump() else { return Err(juv_rt::terr!("ident expected", "ident attendu")) };
        names.push(n.clone());
        tgs.push(name(&n));
        if !p.at_op(",") {
            break;
        }
        p.i += 1;
    }
    let v = if p.at_op("=") {
        p.i += 1;
        // `local f = function(…)…end` → `def f` (B28).
        if tgs.len() == 1 && p.kw("function") {
            p.i += 1;
            let (a, st, b) = super::lpf::body_end(p, false)?;
            return Ok(vec![super::lpf::fn_obj(&names[0], a, st, b)]);
        }
        super::lpe::explist1(p)?
    } else {
        obj("Const", &[("v", Json::Null)])
    };
    Ok(vec![obj("Assign", &[("tg", Json::Arr(tgs)), ("v", v)])])
}

/// `if c then … [elseif …] [else …] end` → chained `If`.
pub fn if_(p: &mut P) -> Result<Json, String> {
    p.i += 1; // `if` ou `elseif`
    let c = super::lpe::expr(p, 0)?;
    p.nl();
    if !p.kw("then") {
        return Err(juv_rt::terr!("`then` expected", "`then` attendu"));
    }
    p.i += 1;
    let b = block(p)?;
    let ore = if p.kw("elseif") {
        vec![if_(p)?]
    } else if p.kw("else") {
        p.i += 1;
        let e = block(p)?;
        if !p.kw("end") {
            return Err(juv_rt::terr!("`end` expected (if)", "`end` attendu (if)"));
        }
        p.i += 1;
        e
    } else {
        if !p.kw("end") {
            return Err(juv_rt::terr!("`end` expected (if)", "`end` attendu (if)"));
        }
        p.i += 1;
        vec![]
    };
    Ok(iff(c, b, ore))
}
