//! Postfixe JS (`jse`) : `f(a, ...r)` → Call (renommages `jsm`),
//! `o.k` → membre (`jsm`), `a[i]`/`a[lo:hi]` → Sub/Slice.

use super::jse::expr;
use super::jsj::{obj, P};
use super::jsl::T;
use super::jsm;
use super::jsm2;
use juv_eval::json_parse::Json;

/// Suite postfixe : `(args)`, `.membre`, `[index|slice]`, `?.`
/// chaînage (`_ocN` + `IfExp`, accès lenient `.get` en chaîne).
pub fn postfix(p: &mut P) -> Result<Json, String> {
    let mut e = super::jse4::primary(p)?;
    let mut opt: Vec<(Json, String)> = vec![]; // (receveur, tmp)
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
                } else if !opt.is_empty()
                    && super::pyexpr::tag(&i) == "Const"
                    && matches!(super::pyexpr::get(&i, "v"),
                                Some(Json::Str(_)))
                {
                    jsm2::osub(e, i) // `?.`/`[k]` chaîné : clé → none
                } else {
                    // `a[i]` → `jget` : absent/OOB → none (undefined).
                    super::jsj::call(super::jsj::name("jget"), vec![e, i])
                }
            };
            p.close(b']')?;
            e = s;
        } else if p.at_op(".") {
            p.i += 1;
            let nm = mname(p)?;
            e = member(p, e, &nm, !opt.is_empty())?;
        } else if p.at_op("?.") {
            p.i += 1;
            p.nl();
            let tmp = format!("_oc{}", p.oc);
            p.oc += 1;
            opt.push((e, tmp.clone()));
            e = super::jsj::name(&tmp);
            if p.at_p(b'(') || p.at_p(b'[') {
                continue; // `a?.(x)`/`a?.[i]` : bras normaux
            }
            let nm = mname(p)?;
            e = member(p, e, &nm, true)?;
        } else if (p.at_op("++") || p.at_op("--"))
            && super::pyexpr::tag(&e) == "Name"
            && p.dp > 0 // imbriqué seul : stmt → `tail_of` (x += 1)
        {
            let add = p.at_op("++");
            p.i += 1; // `x++` → `(w(x, x+1) − 1)` : vieille valeur.
            e = super::jsj::bin(super::jse3::winc(e, add),
                if add { "Sub" } else { "Add" },
                obj("Const", &[("v", super::jsj::jn(1.0))]));
        } else {
            break;
        }
    }
    // Repli `?.` : `_o = recv ; _o is none ? none : <suite sur _o>`.
    let none = || obj("Const", &[("v", Json::Null)]);
    for (recv, tmp) in opt.into_iter().rev() {
        let w = obj("Walrus", &[("n", super::jsj::js(&tmp)), ("v", recv)]);
        e = obj(
            "IfExp",
            &[("test", super::jsj::cmp(w, "Is", none())),
              ("b", none()), ("o", e)],
        );
    }
    Ok(e)
}

fn mname(p: &mut P) -> Result<String, String> {
    let T::Id(nm) = p.bump() else {
        return Err("membre attendu".into());
    };
    Ok(nm)
}

/// `e.nm`/`e.nm(...)` — `oc` = chaîne `?.` (lenient `get`,
/// inconnue → `Sub`) ; `import * as M` → `Attr`.
fn member(p: &mut P, e: Json, nm: &str, oc: bool) -> Result<Json, String> {
    let on_mod = super::pyexpr::tag(&e) == "Name"
        && p.im.iter().any(|m| m == super::pyexpr::s(&e, "id"));
    Ok(if p.at_p(b'(') {
        if on_mod {
            call_expr(p, super::jsj::attr(e, nm))?
        } else {
            jsm::method(p, e, nm, oc)?
        }
    } else if on_mod {
        super::jsj::attr(e, nm)
    } else if oc {
        jsm2::oprop(e, nm)
    } else {
        jsm::prop(e, nm)
    })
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
        if !p.at_op(",") { break; }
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
    let nxt = |p: &mut P| -> Result<Option<Json>, String> {
        Ok(if p.at_op(":") { p.i += 1; p.nl(); eat(p)? } else { None })
    };
    let hi = nxt(p)?;
    let st = nxt(p)?;
    let sl = obj(
        "Slice",
        &[("lo", lo.unwrap_or(Json::Null)), ("hi", hi.unwrap_or(Json::Null)),
          ("st", st.unwrap_or(Json::Null))],
    );
    Ok(obj("Sub", &[("v", v), ("s", sl)]))
}
