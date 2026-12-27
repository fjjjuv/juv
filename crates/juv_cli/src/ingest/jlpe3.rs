//! `atom` Julia (T3) — littéraux, `(e)`, `[a,…]` (+ comp),
//! `{k=>v}`. `infix`/`isa` : `jlpe6` ; postfixe : `jlpe4`.

use super::jlp::P;
use super::jsj::*;
use super::jsl::T;
use juv_eval::json_parse::Json;

/// Atom: literals, `(e)`, `[a,…]` (+ comprehension),
/// `{k=>v}`, ident/keyword, unary `- ~ !`, `|x|->` ? no —
/// `function`/`do` anonymous in stmt only (v0).
pub fn atom(p: &mut P) -> Result<Json, String> {
    match p.peek().clone() {
        T::Num(n) => {
            p.i += 1;
            super::jlpe4::postfix(p, super::jlpe::const_n(n))
        }
        T::Str(s) => {
            p.i += 1;
            super::jlpe4::postfix(p, obj("Const", &[("v", Json::Str(s))]))
        }
        T::P(b'(') => {
            p.i += 1;
            p.nl();
            // `()` → none; `(a, b)` → List (tuple→Juv list).
            if p.at_p(b')') {
                p.i += 1;
                return super::jlpe4::postfix(p, obj("Const", &[("v", Json::Null)]));
            }
            // `(k=v, …)` — tuple nommé Julia → `Dict` (B18).
            if let T::Id(_) = p.peek() {
                if matches!(p.t.get(p.i + 1), Some(T::Op("="))) {
                    let (mut ks, mut vs) = (vec![], vec![]);
                    loop {
                        let T::Id(k) = p.bump() else {
                            return Err(juv_rt::terr!("named tuple key expected", "clé de tuple nommé attendue"));
                        };
                        p.nl();
                        p.op("=")?;
                        p.nl();
                        ks.push(obj("Const", &[("v", Json::Str(k))]));
                        vs.push(super::jlpe::expr(p, 0)?);
                        p.nl();
                        if !p.at_op(",") { break; }
                        p.i += 1;
                        p.nl();
                    }
                    p.p(b')')?;
                    return super::jlpe4::postfix(p, obj("Dict",
                        &[("ks", Json::Arr(ks)), ("vs", Json::Arr(vs))]));
                }
            }
            let e = super::jlpe::expr(p, 0)?;
            if p.at_op(",") {
                let mut es = vec![e];
                while p.at_op(",") {
                    p.i += 1;
                    p.nl();
                    es.push(super::jlpe::expr(p, 0)?);
                }
                p.p(b')')?;
                return super::jlpe4::postfix(p, obj("List", &[("elts", Json::Arr(es))]));
            }
            p.p(b')')?;
            super::jlpe4::postfix(p, e)
        }
        T::P(b'[') => {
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
        T::P(b'{') => {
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
        _ => super::jlpe4::unary_or_id(p),
    }
}
