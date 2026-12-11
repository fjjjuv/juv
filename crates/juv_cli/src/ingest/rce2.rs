//! Atomes Rust : nombres/strings/`true`/`false`, `()` unit→none,
//! `(a,b)`→List tuple, `[a,…]`→List, `[x;n]`→`[x]*n`, `N{…}`→
//! `N(args positionnels)`, `A::b` chemins (`Vec::new`→`[]`…),
//! `Some/Ok`→value, `None`/`Err`→none/`rerr`, `if`/`match`
//! expressions → `IfExp`, `id!(…)` macros → `rce2b`.

use super::jsj::{bin, obj};
use super::jsl::T;
use super::rc::P;
use juv_eval::json_parse::Json;

pub(super) fn atom(p: &mut P) -> Result<Json, String> {
    p.nl();
    match p.bump() {
        T::Num(x) => Ok(super::rlx::jnc(x)),
        T::Str(s) => Ok(obj("Const", &[("v", Json::Str(s))])),
        T::P(c) if c == b'(' => {
            p.nl();
            if p.at_p(b')') {
                p.i += 1;
                return Ok(obj("Const", &[("v", Json::Null)])); // unit
            }
            let e = super::rce::expr(p)?;
            p.nl();
            if p.at_op(",") {
                let mut elts = vec![e];
                while p.at_op(",") {
                    p.i += 1;
                    p.nl();
                    if p.at_p(b')') {
                        break;
                    }
                    elts.push(super::rce::expr(p)?);
                    p.nl();
                }
                p.p(b')')?;
                return Ok(obj("List", &[("elts", Json::Arr(elts))]));
            }
            p.p(b')')?;
            Ok(e)
        }
        T::P(c) if c == b'[' => {
            p.nl();
            if p.at_p(b']') {
                p.i += 1;
                return Ok(obj("List", &[("elts", Json::Arr(vec![]))]));
            }
            let e = super::rce::expr(p)?;
            p.nl();
            if p.at_op(";") {
                p.i += 1; // `[x; n]` — répétition
                let n = super::rce::expr(p)?;
                p.p(b']')?;
                let one = obj("List", &[("elts", Json::Arr(vec![e]))]);
                return Ok(bin(one, "Mult", n));
            }
            let mut elts = vec![e];
            while p.at_op(",") {
                p.i += 1;
                p.nl();
                if p.at_p(b']') {
                    break;
                }
                elts.push(super::rce::expr(p)?);
                p.nl();
            }
            p.p(b']')?;
            Ok(obj("List", &[("elts", Json::Arr(elts))]))
        }
        T::Id(n) if n == "if" => if_expr(p),
        T::Id(n) if n == "match" => super::rcs3::match_expr(p),
        T::Id(n) => ident_expr(p, n),
        t => Err(juv_rt::terr!("unexpected Rust expression: {t:?}", "expression Rust inattendue : {t:?}")),
    }
}

// `ident`/`if`/`match`/struct-lit/path/closure → rce4/rce5.

fn ident_expr(p: &mut P, n: String) -> Result<Json, String> {
    super::rce4::ident_expr(p, n)
}

fn if_expr(p: &mut P) -> Result<Json, String> {
    super::rce5::if_expr(p)
}
