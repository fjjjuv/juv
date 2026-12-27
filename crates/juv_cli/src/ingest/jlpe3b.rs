//! `atom` Julia (suite de `jlpe3.rs`) : `[a,…]` (+ comp,
//! matrice `;`) et `{k=>v}`.

use super::jlp::P;
use super::jsj::obj;
use super::jsl::T;
use juv_eval::json_parse::Json;

/// `[a, …]` (+ comprehension `[e for x in it (if c)]` → `Comp`,
/// matrice `[1 2; 3 4]` → liste de lignes).
pub(super) fn bracket(p: &mut P) -> Result<Json, String> {
    p.i += 1;
    p.nl();
    if p.at_p(b']') {
        p.i += 1;
        return super::jlpe4::postfix(p,
            obj("List", &[("elts", Json::Arr(vec![]))]));
    }
    let e0 = super::jlpe::expr(p, 0)?;
    p.nl();
    // `[e for x in it (if c)]` → `Comp` (1 générateur).
    if p.kw("for") {
        p.i += 1;
        let tg = super::jlps2::pat(p)?;
        if !p.kw("in") {
            return Err(juv_rt::terr!("`for … in` expected", "`for … in` attendu"));
        }
        p.i += 1;
        let it = super::jlpe::expr(p, 0)?;
        let ifs = if p.kw("if") {
            p.i += 1;
            vec![super::jlpe::expr(p, 0)?]
        } else {
            vec![]
        };
        p.p(b']')?;
        let g = Json::Arr(vec![Json::Arr(
            vec![tg, it, Json::Arr(ifs)])]);
        return super::jlpe4::postfix(p, obj("Comp",
            &[("set", Json::Bool(false)), ("e", e0), ("gs", g)]));
    }
    let mut es = vec![e0];
    while p.at_op(",") {
        p.i += 1;
        p.nl();
        es.push(super::jlpe::expr(p, 0)?);
        p.nl();
    }
    // Matrice `[1 2; 3 4]` / multi-lignes → liste de lignes ;
    // `,`-seul reste un vecteur plat.
    if !p.at_p(b']') {
        let mut rows = vec![std::mem::take(&mut es)];
        loop {
            let mut brk = false;
            while matches!(p.peek(), T::Nl) { p.i += 1; brk = true; }
            if p.at_op(";") { p.i += 1; brk = true; }
            if brk { rows.push(vec![]); }
            match p.peek().clone() {
                T::P(b']') => { p.i += 1; break; }
                T::Op(o) if o == "," => {
                    p.i += 1;
                    rows.last_mut().unwrap().push(super::jlpe::expr(p, 0)?);
                }
                T::Eof => return Err(juv_rt::terr!("`]` expected", "`]` attendu")),
                _ => rows.last_mut().unwrap().push(super::jlpe::expr(p, 0)?),
            }
        }
        while rows.last().is_some_and(|r| r.is_empty()) { rows.pop(); }
        let ls: Vec<Json> = rows.into_iter().map(|r| {
            obj("List", &[("elts", Json::Arr(r))])
        }).collect();
        return super::jlpe4::postfix(p,
            obj("List", &[("elts", Json::Arr(ls))]));
    }
    p.p(b']')?;
    super::jlpe4::postfix(p, obj("List", &[("elts", Json::Arr(es))]))
}

/// `{k=>v, …}` → `Pair`s → `dict_of` (jlpe2).
pub(super) fn brace(p: &mut P) -> Result<Json, String> {
    p.i += 1;
    p.nl();
    let mut ps = vec![];
    while !p.at_p(b'}') {
        let k = super::jlpe::expr(p, 0)?;
        p.op("=>")?;
        let v = super::jlpe::expr(p, 0)?;
        ps.push(obj("Pair", &[("k", k), ("v", v)]));
        p.nl();
        if !p.at_op(",") {
            break;
        }
        p.i += 1;
        p.nl();
    }
    p.p(b'}')?;
    super::jlpe4::postfix(p, super::jlpe2::dict_of(ps))
}
