//! Postfix + expr-statements Rust : `f(…)` (routing
//! `Some`/`Ok`→value, `Err`→`rerr`), `v[i]`→`Sub`, `.m(…)`→
//! table `rmet`, `.f`→`attr`, `.0`→`Sub`, `?`→`runwrap`,
//! `.await`→passage, `::<T>` turbofish sauté. `=`/`op=` →
//! `Assign`/`Aug` (cible `attr`/`Sub` directe, `jget`→`jset`).

use super::jsj::{attr, call, name, obj};
use super::jsl::T;
use super::rc::P;
use juv_eval::json_parse::Json;

/// `v(…)`/`v[i]`/`.x`/`.m(…)`/`?` chained.
pub(super) fn postfix(p: &mut P, mut v: Json) -> Result<Json, String> {
    loop {
        p.nl();
        if p.at_p(b'(') {
            p.i += 1;
            let mut a = vec![];
            while !p.at_p(b')') {
                a.push(super::rce::expr(p)?);
                p.nl();
                if p.at_op(",") {
                    p.i += 1;
                } else {
                    break;
                }
            }
            p.p(b')')?;
            v = call_of(p, v, a)?;
        } else if p.at_p(b'[') {
            p.i += 1;
            let s = super::rce::expr(p)?;
            p.p(b']')?;
            v = obj("Sub", &[("v", v), ("s", s)]);
        } else if p.at_op(".") {
            p.i += 1;
            p.nl();
            match p.bump() {
                T::Id(m) => {
                    if m == "await" {
                        continue;
                    }
                    p.nl();
                    if p.at_op("::") {
                        p.i += 1; // turbofish `.m::<T>(…)`
                        let _ = skip_turbo(p);
                    }
                    if p.at_p(b'(') {
                        p.i += 1;
                        let mut a = vec![];
                        while !p.at_p(b')') {
                            a.push(super::rce::expr(p)?);
                            p.nl();
                            if p.at_op(",") {
                                p.i += 1;
                            } else {
                                break;
                            }
                        }
                        p.p(b')')?;
                        v = super::rmet::method(p, v, &m, a)?;
                    } else {
                        v = attr(v, &m);
                    }
                }
                T::Num(x) => {
                    v = obj("Sub", &[("v", v), ("s", super::rlx::jnc(x))]);
                }
                t => return Err(juv_rt::terr!("member expected, got {t:?}", "membre attendu, vu {t:?}")),
            }
        } else if p.at_op("?") {
            p.i += 1;
            v = call(name("runwrap"), vec![v]);
        } else {
            return Ok(v);
        }
    }
}

/// `::<T>` turbofish — saute `<…>` équilibré (`>>`=deux `>`).
pub fn skip_turbo(p: &mut P) -> Result<(), String> {
    if !p.at_op("<") {
        return Ok(());
    }
    let mut d = 0usize;
    loop {
        match p.bump() {
            T::Op("<") => d += 1,
            T::Op(">") => {
                d -= 1;
                if d == 0 {
                    return Ok(());
                }
            }
            T::Op(">>") => {
                d = d.saturating_sub(2);
                if d == 0 {
                    return Ok(());
                }
            }
            T::Eof => return Err(juv_rt::terr!("turbofish `<…>` unclosed", "turbofish `<…>` non fermé")),
            _ => {}
        }
    }
}

/// `f(args)` — name-functions with dedicated semantics; `List`/
/// `Dict` literal called `()` empty = construction (`Vec::new()`…).
fn call_of(_p: &P, f: Json, a: Vec<Json>) -> Result<Json, String> {
    let tg = super::pyexpr::tag(&f);
    if a.is_empty() && matches!(tg, "List" | "Dict" | "Const") {
        return Ok(f);
    }
    if tg == "Name" {
        match super::pyexpr::s(&f, "id") {
            "Some" | "Ok" => return Ok(a.into_iter().next().unwrap_or(Json::Null)),
            "Err" => return Ok(call(name("rerr"), a)),
            "None" => return Ok(obj("Const", &[("v", Json::Null)])),
            _ => {}
        }
    }
    Ok(call(f, a))
}
