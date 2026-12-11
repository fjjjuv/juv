//! Infixe + postfixe Elixir : `|>`→call inversé, `..`/`//`→
//! `range` (incluses), `in`→`In`, `<>`→`Add`, `++`→`Add`,
//! `--`→`lminus`, `::`→passage (binaires v0), compares ;
//! `f(…)`/`f.(…)` appels, `v[i]`→`Sub` 0-base, `x.f`→`jget`.

use super::jsj::*;
use super::elp::P;
use juv_eval::json_parse::Json;

/// `l op r` → Json node.
pub fn infix(_p: &mut P, o: &str, l: Json, r: Json) -> Result<Json, String> {
    Ok(match o {
        ".." => call(name("range"),
            vec![l, bin(r, "Add", obj("Const", &[("v", jn(1.0))]))]),
        "//" => {
            // `a..b//s` — `l` is already `range(a,b+1)`; adds st.
            use super::pyexpr::{arr, tag};
            if tag(&l) == "Call" {
                let f = super::pyexpr::get(&l, "f").unwrap_or(&Json::Null);
                if super::pyexpr::s(f, "id") == "range" {
                    let mut a = arr(&l, "a").to_vec();
                    a.push(r);
                    return Ok(call(name("range"), a));
                }
            }
            return Err(juv_rt::terr!("`//` without `..`", "`//` sans `..`"));
        }
        "in" => cmp(l, "In", r),
        "||" | "|||" | "or" => obj("BoolOp",
            &[("op", js("Or")), ("vals", Json::Arr(vec![l, r]))]),
        "&&" | "&&&" | "and" => obj("BoolOp",
            &[("op", js("And")), ("vals", Json::Arr(vec![l, r]))]),
        "|>" => return pipe(l, r),
        "+" | "++" | "<>" => bin(l, "Add", r),
        "--" => call(name("diff"), vec![l, r]),
        "-" => bin(l, "Sub", r),
        "*" => bin(l, "Mult", r),
        "/" => bin(l, "Div", r),
        "::" => l, // typespec/binaire — effacé v0
        c => {
            let op = match c {
                "==" | "===" => "Eq",
                "!=" | "!==" => "NotEq",
                "<" => "Lt", "<=" => "LtE",
                ">" => "Gt", ">=" => "GtE",
                _ => return Err(juv_rt::terr!("op `{o}` not supported", "op `{o}` non supporté")),
            };
            cmp(l, op, r)
        }
    })
}

/// `x |> f` / `x |> f(a)` → `f(x)` / `f(x, a)` (pipe Elixir).
/// The callee goes through `call_of` again (`Enum.*` routing etc.).
fn pipe(l: Json, r: Json) -> Result<Json, String> {
    use super::pyexpr::{arr, get, tag};
    if tag(&r) == "Call" {
        let mut a = vec![l];
        a.extend(arr(&r, "a").iter().cloned());
        let f = get(&r, "f").cloned().unwrap_or(Json::Null);
        return super::elpe4::call_of(&f, a);
    }
    super::elpe4::call_of(&r, vec![l])
}

/// `f(…)`/`f.(…)`/`v[i]`/`x.f` (non-`f(` — `.f` seul = jget,
/// `.f(`/`f.(` = call). `A.b` module already fused by atom.
pub fn postfix(p: &mut P, mut e: Json) -> Result<Json, String> {
    loop {
        p.nl();
        if p.at_p(b'(') || (p.at_op(".") && matches!(p.at(1), T::P(b'('))) {
            if p.at_op(".") {
                p.i += 1; // `f.(args)` — closure call
            }
            p.i += 1; // `(`
            p.nl();
            let mut a = vec![];
            while !p.at_p(b')') {
                a.push(super::elpe4::arg(p)?);
                p.nl();
                if !p.at_op(",") {
                    break;
                }
                p.i += 1;
                p.nl();
            }
            p.p(b')')?;
            e = super::elpe4::call_of(&e, a)?;
        } else if p.at_p(b'[') {
            p.i += 1;
            p.nl();
            if p.at_p(b']') {
                p.i += 1; // `v[]` → v
                continue;
            }
            let i = super::elpe::expr(p, 0)?;
            p.nl();
            p.p(b']')?;
            e = obj("Sub", &[("v", e), ("s", i)]);
        } else {
            return Ok(e);
        }
    }
}

// `T` used by the `f.(` guard.
use super::jsl::T;
