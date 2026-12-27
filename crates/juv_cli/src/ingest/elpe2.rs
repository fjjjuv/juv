//! Atomes Elixir : num/str (`#{}`→concat `str`), `:a`→`"a"`,
//! `true/false/nil`, `(e)`, `fn`→Lambda, `if`/`case`/`cond`/
//! `for`/`receive`/`try` as EXPR (value), unary `-`/`+`/
//! `!`/`not`/`^`(pin)/`&`(capture)/`@`(attr). Littéraux
//! composés `[`/`{`/`%` → `elpe2b`.

use super::jsj::*;
use super::jsl::T;
use super::elp::P;
use juv_eval::json_parse::Json;

pub fn atom(p: &mut P) -> Result<Json, String> {
    p.nl();
    if p.at_op("-") || p.at_op("+") || p.at_op("!") || p.at_op("~")
        || p.kw("not")
    {
        let minus = p.at_op("-");
        let plus = p.at_op("+");
        p.i += 1;
        let v = atom(p)?;
        return Ok(if plus {
            v // `+e` unaire → passage
        } else {
            obj("UnOp", &[("op", js(if minus { "USub" } else { "Not" })),
                ("v", v)])
        });
    }
    if p.at_op("^") {
        p.i += 1;
        return atom(p); // `^x` pin — v0 effacé
    }
    if p.at_op("&") {
        p.i += 1;
        // `&N` — paramètre positionnel de capture → `Name(_aN)`.
        if let T::Num(n) = p.peek().clone() {
            p.i += 1;
            return Ok(name(&format!("_a{}", n as usize)));
        }
        let e = super::elpe::expr(p, 0)?;
        // `& (&1 + &2)` → `lambda _a1.._amax: e` (B32).
        let mx = super::elpe4::max_cap(&e);
        if mx > 0 {
            let args: Vec<Json> = (1..=mx)
                .map(|i| js(&format!("_a{i}")))
                .collect();
            return Ok(obj("Lambda",
                &[("args", Json::Arr(args)), ("v", e)]));
        }
        // `&f/N` (lu comme `f/N` Div) → `lambda _a0.._aN-1: f(_a*)`.
        if super::pyexpr::tag(&e) == "BinOp"
            && super::pyexpr::s(&e, "op") == "Div"
        {
            let r = super::pyexpr::get(&e, "r").unwrap_or(&Json::Null);
            if super::pyexpr::tag(r) == "Const" {
                let n = match super::pyexpr::get(r, "v") {
                    Some(Json::Num(x)) => *x as usize,
                    _ => 1,
                };
                let l = super::pyexpr::get(&e, "l")
                    .cloned()
                    .unwrap_or(Json::Null);
                let args: Vec<Json> = (0..n)
                    .map(|i| js(&format!("_a{i}")))
                    .collect();
                let a: Vec<Json> = (0..n)
                    .map(|i| name(&format!("_a{i}")))
                    .collect();
                let v = super::elpe4::call_of(&l, a)?;
                return Ok(obj("Lambda",
                    &[("args", Json::Arr(args)), ("v", v)]));
            }
        }
        return Ok(e);
    }
    if p.at_op("@") {
        p.i += 1; // `@attr` en expression → `_at_x`
        let n = super::elpb::ident(p)?;
        return Ok(name(&format!("_at_{n}")));
    }
    let e = match p.bump() {
        T::Num(n) => obj("Const", &[("v", jn(n))]),
        T::Str(s) => super::elpe2b::interp(&s, &p.mods)?,
        T::Id(s) => super::elpe2c::id_or_kw(p, &s)?,
        T::P(b'(') => {
            let e = super::elpe::expr(p, 0)?;
            p.p(b')')?;
            e
        }
        T::P(b'[') => super::elpe2b::list_or_kw(p)?,
        T::P(b'{') => {
            // tuple `{a, b}` → List v0
            let mut es = vec![];
            while !p.at_p(b'}') {
                es.push(super::elpe::expr(p, 0)?);
                p.nl();
                if !p.at_op(",") {
                    break;
                }
                p.i += 1;
                p.nl();
            }
            p.p(b'}')?;
            obj("List", &[("elts", Json::Arr(es))])
        }
        T::Op("%") => super::elpe2b::map_lit(p)?,
        t => return Err(juv_rt::terr!("expression expected, got {t:?}", "expression attendue, vu {t:?}")),
    };
    super::elpe3::postfix(p, e)
}
