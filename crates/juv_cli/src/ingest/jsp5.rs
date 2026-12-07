//! `switch` fallthrough exact — `for _swo in range(1):` +
//! drapeaux `_swf` (vu un case) / `_swm` (un case a matché).
//! Chaque case = `if _sw==v or _swf:` → `_swf=_swm=true` puis
//! le corps (le `break` interne sort du `for` — vrai break Juv) ;
//! `default` = `if not _swm or _swf:`. Parse/`Match` : `jsp4`.
//! `continue` dans un case → `raise _Lc_JCnt()` (jscnt).

use super::jse::expr;
use super::jsj::{assign, call, cmp, jn, js, name, obj, P};
use super::jsp4::Groupe;
use juv_eval::json_parse::Json;

pub fn switch_(p: &mut P) -> Result<Json, String> {
    p.i += 1;
    p.open(b'(')?;
    let subj = expr(p)?;
    p.close(b')')?;
    p.nl();
    p.p(b'{')?;
    let cs = super::jsp4::parse_switch(p)?;
    Ok(if super::jsp4::matchable(&cs) {
        super::jsp4::emit_match(subj, cs)
    } else {
        emit_flags(subj, cs)
    })
}

/// Drapeaux — fallthrough exact via `for _swo in range(1):`.
fn emit_flags(subj: Json, cs: Vec<Groupe>) -> Json {
    let fals = || obj("Const", &[("v", Json::Bool(false))]);
    let body: Vec<Json> = cs.into_iter().map(case_if).collect();
    let lo = obj("For", &[
        ("tg", name("_swo")),
        ("it", call(name("range"), vec![obj("Const", &[("v", jn(1.0))])])),
        ("body", Json::Arr(body)),
        ("ore", Json::Arr(vec![]))]);
    obj("If", &[("test", obj("Const", &[("v", Json::Bool(true))])),
        ("body", Json::Arr(vec![
            assign(name("_sw"), subj),
            assign(name("_swf"), fals()),
            assign(name("_swm"), fals()),
            lo])),
        ("ore", Json::Arr(vec![]))])
}

/// `if conds or _swf: _swf=_swm=true; body` — `def` →
/// `if not _swm or _swf:` (default, fallthrough compris).
fn case_if((vals, def, mut body): Groupe) -> Json {
    let tru = obj("Const", &[("v", Json::Bool(true))]);
    let mut head = vec![assign(name("_swf"), tru.clone()),
        assign(name("_swm"), tru)];
    super::jscnt::cont_to_raise(&mut body); // `continue` → raise
    head.append(&mut body);
    let test = if def {
        obj("BoolOp", &[("op", js("Or")), ("vals", Json::Arr(vec![
            obj("UnOp", &[("op", js("Not")), ("v", name("_swm"))]),
            name("_swf")]))])
    } else {
        let mut conds: Vec<Json> = vals.into_iter()
            .map(|v| cmp(name("_sw"), "Eq", v))
            .collect();
        conds.push(name("_swf"));
        if conds.len() == 1 {
            conds.pop().unwrap()
        } else {
            obj("BoolOp", &[("op", js("Or")), ("vals", Json::Arr(conds))])
        }
    };
    obj("If", &[("test", test), ("body", Json::Arr(head)),
        ("ore", Json::Arr(vec![]))])
}

/// `delete e` — `a[0]` littéral → trou `none` (longueur JS
/// conservée) ; sinon `jse3::delete_of` (`jdel`/`jset`).
pub fn del_stmt(p: &mut P) -> Result<Vec<Json>, String> {
    p.i += 1;
    let t = super::jse::expr(p)?;
    let s = super::pyexpr::get(&t, "s").cloned().unwrap_or(Json::Null);
    let hole = super::pyexpr::tag(&t) == "Sub"
        && super::pyexpr::tag(&s) == "Const"
        && matches!(super::pyexpr::get(&s, "v"), Some(Json::Num(_)));
    if hole {
        let n = obj("Const", &[("v", Json::Null)]);
        Ok(vec![assign(t, n)])
    } else {
        let v = super::jse3::delete_of(t)?;
        Ok(vec![obj("ExprStmt", &[("v", v)])])
    }
}
