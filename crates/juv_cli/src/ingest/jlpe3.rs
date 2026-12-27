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
        T::P(b'[') => super::jlpe3b::bracket(p),
        T::P(b'{') => super::jlpe3b::brace(p),
        _ => super::jlpe4::unary_or_id(p),
    }
}
