//! Postfixe JS (`jse`) : `f(a, ...r)` → Call (renommages `jsm`),
//! `o.k` → membre (`jsm`), `a[i]`/`a[lo:hi]` → Sub/Slice.

use super::jse::expr;
use super::jsj::{obj, P};
use super::jsl::T;
use super::jsm;
use juv_eval::json_parse::Json;

/// Suite postfixe : `(args)`, `.membre`, `[index|slice]`.
pub fn postfix(p: &mut P) -> Result<Json, String> {
    let mut e = super::jse4::primary(p)?;
    loop {
        p.nl_before_cont();
        if p.at_p(b'(') {
            e = call_expr(p, e)?;
        } else if p.at_p(b'[') {
            p.open(b'[')?;
            let s = if p.at_op(":") || p.at_p(b']') {
                slice(p, e.clone(), None)?
            } else {
                let i = expr(p)?;
                if p.at_op(":") {
                    slice(p, e.clone(), Some(i))?
                } else {
                    obj("Sub", &[("v", e), ("s", i)])
                }
            };
            p.close(b']')?;
            e = s;
        } else if p.at_op(".") {
            p.i += 1;
            let T::Id(nm) = p.bump() else {
                return Err("membre attendu après '.'".into());
            };
            e = if p.at_p(b'(') {
                jsm::method(p, e, &nm)?
            } else {
                jsm::prop(e, &nm)
            };
        } else {
            // `x++`/`x--` : laissés à `tail_of` (statement) — en
            // sous-expression le délimiteur suivant refusera.
            return Ok(e);
        }
    }
}

fn call_expr(p: &mut P, f: Json) -> Result<Json, String> {
    p.open(b'(')?;
    let mut a = vec![];
    while !p.at_p(b')') {
        if p.at_op("...") {
            p.i += 1;
            a.push(obj("Star", &[("v", expr(p)?)]));
        } else {
            a.push(expr(p)?);
        }
        p.nl();
        if !p.at_op(",") {
            break;
        }
        p.i += 1;
        p.nl();
    }
    p.close(b')')?;
    Ok(jsm::callee(f, a))
}

/// `v[lo:hi[:st]]` — `lo` éventuellement déjà lu ; produit
/// `Sub{v, Slice{lo,hi,st}}`.
fn slice(p: &mut P, v: Json, lo: Option<Json>) -> Result<Json, String> {
    let eat = |p: &mut P| -> Result<Option<Json>, String> {
        if p.at_op(":") || p.at_p(b']') {
            Ok(None)
        } else {
            Ok(Some(expr(p)?))
        }
    };
    let hi = if p.at_op(":") {
        p.i += 1;
        p.nl();
        eat(p)?
    } else {
        None
    };
    let st = if p.at_op(":") {
        p.i += 1;
        p.nl();
        eat(p)?
    } else {
        None
    };
    let sl = obj(
        "Slice",
        &[("lo", lo.unwrap_or(Json::Null)), ("hi", hi.unwrap_or(Json::Null)),
          ("st", st.unwrap_or(Json::Null))],
    );
    Ok(obj("Sub", &[("v", v), ("s", sl)]))
}
