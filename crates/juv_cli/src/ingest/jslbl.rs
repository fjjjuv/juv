//! Labels JS `lbl: stmt` → exceptions sentinelles : `break lbl` →
//! `raise _Lb_lbl()` caught by a `try` around the stmt; `continue
//! lbl` → `raise _Lc_lbl()` caught inside the loop
//! (absorbé = itération suivante). Classes `_Lb_lbl`/`_Lc_lbl` en
//! head of the `try` — nested labels = distinct classes.
//! `continue` in a switch case: `_Lc_JCnt` (jscnt).

use super::jsj::{call, js, name, obj, P};
use super::pyexpr::{get, tag};
use juv_eval::json_parse::Json;

pub(super) fn cls(n: &str) -> Json { // `class n: pass`
    obj("Class", &[("name", js(n)),
        ("body", Json::Arr(vec![obj("Pass", &[])])),
        ("bases", Json::Arr(vec![])), ("decs", Json::Arr(vec![]))])
}

/// `try: <body> except <ty>: pass`.
pub(super) fn tryp(body: Vec<Json>, ty: Json) -> Json {
    let h = Json::Arr(vec![ty, Json::Null,
        Json::Arr(vec![obj("Pass", &[])])]);
    obj("Try", &[("body", Json::Arr(body)),
        ("hs", Json::Arr(vec![h])),
        ("ore", Json::Arr(vec![])), ("fin", Json::Arr(vec![]))])
}

/// `raise _Lb_lbl()`/`_Lc_lbl()` — `break`/`continue` + label.
pub(super) fn raise(lbl: &str, cont: bool) -> Json {
    let k = if cont { "_Lc_" } else { "_Lb_" };
    obj("Raise", &[("v", call(name(&format!("{k}{lbl}")), vec![]))])
}

/// `body` boucle → `try: body except _Lc_lbl: pass` (`continue lbl`
/// absorbé = itération suivante).
fn wrap_body(s: &Json, lc: &str) -> Json {
    let t = tag(s);
    if t != "For" && t != "While" {
        return s.clone();
    }
    let Json::Arr(bs) = get(s, "body").cloned().unwrap_or(Json::Arr(vec![]))
        else { return s.clone() };
    let mut s2 = s.clone();
    if let Json::Obj(fs) = &mut s2 {
        fs.insert("body".into(), Json::Arr(vec![tryp(bs, name(lc))]));
    }
    s2
}

/// `lbl: S` — `try: class _Lb/_Lc_lbl; <S′> except _Lb_lbl: pass`.
pub fn labeled(p: &mut P, lbl: &str) -> Result<Vec<Json>, String> {
    p.nl();
    let lc = format!("_Lc_{lbl}");
    let mut body = vec![cls(&format!("_Lb_{lbl}")), cls(&lc)];
    for s in super::jsp::stmt(p)? {
        body.push(wrap_body(&s, &lc));
    }
    Ok(vec![tryp(body, name(&format!("_Lb_{lbl}")))])
}

/// `e` + `:` (`_` arm) — `lbl: stmt` or error.
pub fn named(p: &mut P, e: &Json) -> Result<Vec<Json>, String> {
    p.i += 1;
    if tag(e) != "Name" {
        return Err(juv_rt::terr!("label : ident expected", "label : ident attendu"));
    }
    match get(e, "id") {
        Some(Json::Str(s)) => labeled(p, &s.clone()),
        _ => Err(juv_rt::terr!("label : ident expected", "label : ident attendu")),
    }
}

/// `{…}` → stmts internes ; statement seul → vec d'un coup.
pub(super) fn suite(p: &mut super::jsj::P)
    -> Result<Vec<Json>, String>
{
    p.nl();
    if p.at_p(b'{') {
        p.i += 1;
        let mut v = vec![];
        loop {
            super::jsj2::semi(p);
            if p.at_p(b'}') {
                p.i += 1;
                return Ok(v);
            }
            if matches!(p.peek(), super::jsl::T::Eof) {
                return Err(juv_rt::terr!("'}}' missing", "'}}' manquant"));
            }
            v.extend(super::jsp::stmt(p)?);
            super::jsj2::boundary(p)?;
        }
    }
    super::jsp::stmt(p)
}
