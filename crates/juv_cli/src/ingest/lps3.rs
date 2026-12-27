//! Statement `a = e` / `a, b = e, …` / call `f(…)` — the
//! cibles `t.k`/`t[k]` (émises `jget`/`lget`) deviennent
//! `jset`/`lset`; missing values → `none` (Lua rule).

use super::jsj::{call, name, obj};
use super::lp::P;
use juv_eval::json_parse::Json;

fn ncall(n: &str, a: Vec<Json>) -> Json {
    call(name(n), a)
}

/// `Name` target → assign; `jget`/`lget` call → `jset`/`lset`.
fn setter(tg: &Json, v: Json) -> Result<Json, String> {
    use super::pyexpr::{arr, s, tag};
    if tag(tg) == "Name" {
        return Ok(obj("Assign",
            &[("tg", Json::Arr(vec![tg.clone()])), ("v", v)]));
    }
    // `jget(recv, k)` → `jset(recv, k, v)` ; `lget` → `lset`.
    let f = super::pyexpr::get(tg, "f").unwrap_or(&Json::Null);
    let set = match (tag(tg), s(f, "id")) {
        ("Call", "jget") => "jset",
        ("Call", "lget") => "lset",
        _ => return Err(juv_rt::terr!("assignment target expected", "cible d'assignation attendue")),
    };
    let a = arr(tg, "a");
    Ok(obj("ExprStmt", &[("v", ncall(set,
        vec![a[0].clone(), a[1].clone(), v]))]))
}

/// `a = e` / `a, b = e, …` / `f(…)` call or expr statement.
/// Missing values → `none` (Lua rule: `a, b = 1` → b=nil).
pub fn assign_or_call(p: &mut P) -> Result<Vec<Json>, String> {
    let tg = super::lpe3::suffixed(p)?;
    let sett = matches!(super::pyexpr::tag(&tg), "Name")
        || (super::pyexpr::tag(&tg) == "Call"
            && matches!(super::pyexpr::s(
                super::pyexpr::get(&tg, "f").unwrap_or(&Json::Null),
                "id"), "jget" | "lget"));
    if !sett || (!p.at_op("=") && !p.at_op(",")) {
        return Ok(vec![obj("ExprStmt", &[("v", tg)])]);
    }
    let mut tgs = vec![tg];
    while p.at_op(",") {
        p.i += 1;
        let t = super::lpe3::suffixed(p)?;
        setter(&t, Json::Null)?; // validates the target
        tgs.push(t);
    }
    p.op("=")?;
    // `f = function(…)…end` → `def f` (B28, cible Name unique).
    if tgs.len() == 1 && p.kw("function")
        && super::pyexpr::tag(&tgs[0]) == "Name" {
        let nm = super::pyexpr::s(&tgs[0], "id").to_string();
        p.i += 1;
        let (a, st, b) = super::lpf::body_end(p, false)?;
        return Ok(vec![super::lpf::fn_obj(&nm, a, st, b)]);
    }
    let mut vs = super::lpe::explist(p)?;
    while vs.len() < tgs.len() {
        vs.push(obj("Const", &[("v", Json::Null)]));
    }
    if tgs.iter().all(|t| super::pyexpr::tag(t) == "Name") {
        return Ok(vec![obj("Assign", &[("tg", Json::Arr(tgs)),
            ("v", if vs.len() == 1 { vs.pop().unwrap() }
                 else { obj("List", &[("elts", Json::Arr(vs))]) })])]);
    }
    tgs.iter().zip(vs).map(|(t, v)| setter(t, v)).collect()
}
