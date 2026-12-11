//! Expressions Rust — Pratt. `as T` → passage (type sauté),
//! `a..b`/`a..=b`/`..b`/`..=b` → `range(...)`, `&&`/`||` →
//! `BoolOp`, bitops → `BinOp` (`BitOr`/`LShift`…), `!`→`Not`,
//! `*`/`&`/`&mut` → passage, `-`/`+` unaires, `?` postfix →
//! `runwrap` (rce3).

use super::jsj::{bin, call, cmp, js, name, obj};
use super::jsl::T;
use super::rc::P;
use juv_eval::json_parse::Json;

fn prec(o: &str) -> i32 {
    match o {
        "||" => 1,
        "&&" => 2,
        "==" | "!=" | "<" | "<=" | ">" | ">=" => 3,
        "|" => 4,
        "^" => 5,
        "&" => 6,
        "<<" | ">>" => 7,
        "+" | "-" => 8,
        "*" | "/" | "%" => 9,
        _ => 0,
    }
}

fn op_prec(t: &T) -> i32 {
    if let T::Op(o) = t { prec(o) } else { 0 }
}

/// Full expression: `binary` + `..`/`..=` tail (loosest)
/// → `range`; `..b` prefix → `range(0,b)`.
pub fn expr(p: &mut P) -> Result<Json, String> {
    p.nl();
    if p.at_op("..") || p.at_op("..=") {
        let inc = p.at_op("..=");
        p.i += 1;
        let hi = expr(p)?;
        return Ok(range(p, super::rlx::jnc(0.0), hi, inc));
    }
    let c = binary(p, 1)?;
    if !p.at_op("..") && !p.at_op("..=") {
        return Ok(c);
    }
    let inc = p.at_op("..=");
    p.i += 1;
    if matches!(p.peek(), T::P(b')') | T::P(b']') | T::P(b'}'))
        || p.at_op(",")
        || p.at_op(";")
    {
        return Err(juv_rt::terr!("range without upper bound (v0)", "range sans borne haute (v0)"));
    }
    let hi = binary(p, 1)?;
    Ok(range(p, c, hi, inc))
}

/// `a..b` → `range(a,b)` ; `a..=b` → `range(a,b+1)`.
fn range(_p: &P, lo: Json, hi: Json, inc: bool) -> Json {
    let hi = if inc { bin(hi, "Add", super::rlx::jnc(1.0)) } else { hi };
    call(name("range"), vec![lo, hi])
}

fn binary(p: &mut P, min: i32) -> Result<Json, String> {
    let mut l = unary(p)?;
    loop {
        p.nl();
        if p.kw("as") && 10 >= min {
            p.i += 1;
            super::rct::skip_ty(p)?;
            continue; // `x as T` — type effacé
        }
        let pr = op_prec(p.peek());
        if pr < min {
            return Ok(l);
        }
        let T::Op(o) = p.bump() else { unreachable!() };
        p.nl();
        let r = binary(p, pr + 1)?;
        l = match o {
            "||" => obj("BoolOp", &[("op", js("Or")),
                ("vals", Json::Arr(vec![l, r]))]),
            "&&" => obj("BoolOp", &[("op", js("And")),
                ("vals", Json::Arr(vec![l, r]))]),
            "==" => cmp(l, "Eq", r),
            "!=" => cmp(l, "NotEq", r),
            "<" => cmp(l, "Lt", r),
            "<=" => cmp(l, "LtE", r),
            ">" => cmp(l, "Gt", r),
            ">=" => cmp(l, "GtE", r),
            "|" => bin(l, "BitOr", r),
            "&" => bin(l, "BitAnd", r),
            "^" => bin(l, "BitXor", r),
            "<<" => bin(l, "LShift", r),
            ">>" => bin(l, "RShift", r),
            "+" => bin(l, "Add", r),
            "-" => bin(l, "Sub", r),
            "*" => bin(l, "Mult", r),
            "/" => bin(l, "Div", r),
            "%" => bin(l, "Mod", r),
            _ => unreachable!(),
        };
    }
}

/// Unaire : `-`/`!`/`~`→UnOp, `*`/`&`/`&mut`/`+`→passage,
/// `|`/`||`/`move` → closure (rce2).
fn unary(p: &mut P) -> Result<Json, String> {
    p.nl();
    if p.at_op("-") {
        p.i += 1;
        return Ok(obj("UnOp", &[("op", js("USub")), ("v", unary(p)?)]));
    }
    if p.at_op("!") {
        p.i += 1;
        return Ok(obj("UnOp", &[("op", js("Not")), ("v", unary(p)?)]));
    }
    if p.at_op("~") {
        p.i += 1;
        return Ok(obj("UnOp", &[("op", js("Invert")), ("v", unary(p)?)]));
    }
    if p.at_op("*") || p.at_op("&") || p.at_op("+") || p.at_op("&&") {
        p.i += 1;
        if p.kw("mut") || p.kw("const") {
            p.i += 1;
        }
        return unary(p); // `*x`/`&x`/`&mut x` — réfs effacées
    }
    if p.kw("move") || p.kw("box") {
        p.i += 1;
        return unary(p);
    }
    if p.at_op("|") || p.at_op("||") {
        return super::rce5::closure(p);
    }
    if p.kw("unsafe") {
        return Err(juv_rt::terr!("`unsafe` block in expression (v0)", "bloc `unsafe` en expression (v0)"));
    }
    let a = super::rce2::atom(p)?;
    super::rce3::postfix(p, a)
}
