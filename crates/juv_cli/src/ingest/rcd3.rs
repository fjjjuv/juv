//! Items divers : `enum`→consts `N_V`, `use`/`trait`/`type`/
//! `union`/`extern`/`macro*` sautés, `mod m {}` aplati,
//! `const`/`static`→Assign, `pub`→qualifieur.

use super::jsj::{assign, name, obj};
use super::jsl::T;
use super::rc::P;
use juv_eval::json_parse::Json;

/// `enum N { A, B = e, C(T) }` — variants unitaires → consts
/// `N_A = idx`; data-carrying variants → refused v0.
pub fn enum_(p: &mut P) -> Result<Vec<Json>, String> {
    p.i += 1;
    let T::Id(n) = p.bump() else {
        return Err(juv_rt::terr!("enum name expected", "nom d'enum attendu"));
    };
    p.enums.insert(n.clone());
    if p.at_op("<") {
        let _ = p.skip_bal(b'<');
    }
    p.p(b'{')?;
    let (mut out, mut k) = (vec![], 0f64);
    while !p.at_p(b'}') {
        p.semi();
        p.attrs();
        if p.at_p(b'}') {
            break;
        }
        let T::Id(v) = p.bump() else {
            return Err(juv_rt::terr!("enum variant expected", "variant d'enum attendu"));
        };
        let v = format!("{n}_{v}");
        let e = if p.at_p(b'(') || p.at_p(b'{') {
            return Err(juv_rt::terr!("variant with data not supported (enum v0)", "variant à données non supporté (enum v0)"));
        } else if p.at_op("=") {
            p.i += 1;
            let e = super::rce::expr(p)?;
            // explicit discriminant → the counter follows (const only)
            if let Json::Obj(o) = &e {
                if let Some(Json::Num(x)) = o.get("v") {
                    k = *x;
                }
            }
            e
        } else {
            super::rlx::jnc(k)
        };
        out.push(assign(name(&v), e));
        k += 1.0;
        p.nl();
        if p.at_op(",") {
            p.i += 1;
        }
    }
    p.p(b'}')?;
    Ok(out)
}

/// `use … ;` / `use …::*;` → sauté.
pub fn use_(p: &mut P) -> Result<Vec<Json>, String> {
    while !p.at_op(";") && !matches!(p.peek(), T::Eof) {
        p.i += 1;
    }
    p.semi();
    Ok(vec![])
}

/// `mod m ;` → sauté ; `mod m { items }` → aplatis.
pub fn mod_(p: &mut P) -> Result<Vec<Json>, String> {
    p.i += 1;
    if matches!(p.peek(), T::Id(_)) {
        p.i += 1;
    }
    p.nl();
    if p.at_op(";") {
        p.i += 1;
        return Ok(vec![]);
    }
    p.p(b'{')?;
    super::rcs::block(p)
}

/// `trait`/`type`/`union`/`extern`/`macro*` — items sautés
/// (until `;` or balanced `{}` block).
pub fn skip_item(p: &mut P) -> Result<Vec<Json>, String> {
    while !matches!(p.peek(), T::Eof | T::P(b'{')) && !p.at_op(";") {
        p.i += 1;
    }
    if p.at_p(b'{') {
        let _ = p.skip_bal(b'{');
    } else {
        p.semi();
    }
    Ok(vec![])
}

/// `const`/`static` `N: T = e ;` → `N = e`.
pub fn const_(p: &mut P) -> Result<Vec<Json>, String> {
    p.i += 1;
    if p.kw("mut") {
        p.i += 1;
    }
    let T::Id(n) = p.bump() else {
        return Err(juv_rt::terr!("const name expected", "nom de const attendu"));
    };
    if p.at_op(":") {
        p.i += 1;
        super::rct::skip_ty(p)?;
    }
    let v = if p.at_op("=") {
        p.i += 1;
        super::rce::expr(p)?
    } else {
        obj("Const", &[("v", Json::Null)])
    };
    p.semi();
    Ok(vec![assign(name(&n), v)])
}

/// `pub`/`pub(crate)`/`pub(super)`/`pub(in …)` → qualifieur sauté,
/// then the next item.
pub fn pub_(p: &mut P) -> Result<Vec<Json>, String> {
    p.i += 1;
    if p.at_p(b'(') {
        let _ = p.skip_bal(b'(');
    }
    super::rcs::stmt(p)
}
