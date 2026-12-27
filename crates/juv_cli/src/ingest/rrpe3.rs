//! Infixe + postfixe R (T3) : `a:b`→`range(a,b+1)`, `%x%`,
//! `|`/`&`→BoolOp, `|>`→call inversé ; `v[i]`→`lget` (1-base),
//! `v[i:j]`→Slice `v[i-1:j]`, `v[[i]]`→`lget`, `x$a`/`x@a`→
//! `jget`, `pkg::f`→`f` (namespace effacé v0).

use super::jsj::*;
use super::rrp::P;
use juv_eval::json_parse::Json;

/// `l op r` → Json node.
pub fn infix(o: &str, l: Json, r: Json) -> Result<Json, String> {
    Ok(match o {
        ":" => call(name("range"),
            vec![l, bin(r, "Add", obj("Const", &[("v", jn(1.0))]))]),
        "%%" => bin(l, "Mod", r),
        "%/%" => bin(l, "FloorDiv", r),
        "%*%" => call(name("n_dot"), vec![l, r]),
        "%in%" => cmp(l, "In", r),
        "|" | "||" => obj("BoolOp",
            &[("op", js("Or")), ("vals", Json::Arr(vec![l, r]))]),
        "&" | "&&" => obj("BoolOp",
            &[("op", js("And")), ("vals", Json::Arr(vec![l, r]))]),
        // Vectorisation R (B19) : `+`/`-`/`*`/`/`/`^` passent par
        // les builtins broadcast `n_*` (scalaire = vecteur de 1).
        "+" => call(name("n_add"), vec![l, r]),
        "-" => call(name("n_sub"), vec![l, r]),
        "*" => call(name("n_mul"), vec![l, r]),
        "/" => call(name("n_div"), vec![l, r]),
        "^" => call(name("n_pow"), vec![l, r]),
        "|>" => return pipe(l, r),
        "~" => return Err(juv_rt::terr!("`~` formula not supported (v0)", "`~` formule non supporté (v0)")),
        c => {
            let op = match c {
                "==" => "Eq", "!=" => "NotEq", "<" => "Lt",
                "<=" => "LtE", ">" => "Gt", ">=" => "GtE",
                _ => return Err(juv_rt::terr!("op `{o}` not supported", "op `{o}` non supporté")),
            };
            cmp(l, op, r)
        }
    })
}

/// `x |> f` / `x |> f(a)` → `f(x)` / `f(x, a)` (pipe R 4.1).
fn pipe(l: Json, r: Json) -> Result<Json, String> {
    use super::pyexpr::{arr, get, tag};
    if tag(&r) == "Call" {
        let mut a = vec![l];
        a.extend(arr(&r, "a").iter().cloned());
        let f = get(&r, "f").cloned().unwrap_or(Json::Null);
        return Ok(call(f, a));
    }
    Ok(call(r, vec![l]))
}

/// `f(…)`, `v[i(,j…)]`/`v[[i]]`/`v[a:b]`, `x$a`/`x@a`/`pkg::f`.
pub fn postfix(p: &mut P, mut e: Json) -> Result<Json, String> {
    loop {
        if p.at_p(b'(') {
            p.i += 1;
            p.nl();
            let mut a = vec![];
            while !p.at_p(b')') {
                a.push(super::rrpe4::arg(p)?);
                p.nl();
                if !p.at_op(",") {
                    break;
                }
                p.i += 1;
                p.nl();
            }
            p.p(b')')?;
            e = super::rrpe4::call_of(&e, a)?;
        } else if p.at_p(b'[') || p.at_op("[[") {
            let dbl = p.at_op("[[");
            p.i += 1;
            p.nl();
            if p.at_p(b']') || p.at_op("]]") {
                p.i += 1; // `v[]` → v
                continue;
            }
            e = super::rrpe6::index(p, e, dbl)?;
        } else if p.at_op("$") || p.at_op("@") {
            p.i += 1;
            let f = super::rrpb::ident(p)?;
            e = call(name("jget"), vec![e,
                obj("Const", &[("v", Json::Str(f))])]);
        } else if p.at_op("::") || p.at_op(":::") {
            p.i += 1;
            let f = super::rrpb::ident(p)?; // `pkg::f` → `f` (v0)
            e = name(&f);
        } else {
            return Ok(e);
        }
    }
}

// `index`/`more_idx`/`range_of`/`close_idx` : `rrpe6.rs`.