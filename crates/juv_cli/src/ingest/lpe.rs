//! Expressions Lua → Json : Pratt binaire + unaires
//! `not`/`-`/`#`/`~` ; postfixe `a.b`, `a[k]`, `f(…)`, `o:m(…)`,
//! `f"s"`, `f{…}` ; tables `{…}` (positionnelle → `List`, nommée
//! → `Dict`, mixte → `Dict` clés 1..n). `..` → concat `str`+`+`,
//! `^` → `Pow`, bitwise → builtins (`bor`/`band`/`bxor`/`shl`/`shr`).

use super::jsj::{bin, call, cmp, jn, js, name, obj};
use super::jsl::T;
use super::lp::P;
use juv_eval::json_parse::Json;

fn ncall(n: &str, a: Vec<Json>) -> Json {
    call(name(n), a)
}

/// `(lbp, rbp)` per op; `None` = not a binary op.
fn bp(p: &P) -> Option<(u8, u8, &'static str)> {
    let (k, o) = if let T::Id(k) = p.peek() {
        (k.as_str(), "")
    } else if let T::Op(o) = p.peek() {
        ("", *o)
    } else {
        ("", "")
    };
    Some(match (k, o) {
        ("or", _) => (1, 2, "or"),
        ("and", _) => (3, 4, "and"),
        (_, "<") => (5, 6, "Lt"), (_, ">") => (5, 6, "Gt"),
        (_, "<=") => (5, 6, "LtE"), (_, ">=") => (5, 6, "GtE"),
        (_, "==") => (5, 6, "Eq"), (_, "~=") => (5, 6, "NotEq"),
        (_, "|") => (7, 8, "bor"), (_, "~") => (9, 10, "bxor"),
        (_, "&") => (11, 12, "band"),
        (_, "<<") => (13, 14, "shl"), (_, ">>") => (13, 14, "shr"),
        (_, "..") => (15, 15, "cat"),
        (_, "+") => (17, 18, "Add"), (_, "-") => (17, 18, "Sub"),
        (_, "*") => (19, 20, "Mult"), (_, "/") => (19, 20, "Div"),
        (_, "//") => (19, 20, "FloorDiv"), (_, "%") => (19, 20, "Mod"),
        (_, "^") => (23, 22, "Pow"),
        _ => return None,
    })
}

/// Applies binary op `k` to `l`,`r` (Concat via `str()`+`+`).
fn apply(k: &str, l: Json, r: Json) -> Json {
    match k {
        "or" | "and" => obj("BoolOp", &[
            ("op", js(if k == "or" { "Or" } else { "And" })),
            ("vals", Json::Arr(vec![l, r]))]),
        "Lt" | "Gt" | "LtE" | "GtE" | "Eq" | "NotEq" => cmp(l, k, r),
        "bor" | "band" | "bxor" | "shl" | "shr" => {
            ncall(k, vec![l, r])
        }
        "cat" => bin(ncall("str", vec![l]), "Add", ncall("str", vec![r])),
        _ => bin(l, k, r),
    }
}

/// `e, e, …` → list of exprs.
pub(super) fn explist(p: &mut P) -> Result<Vec<Json>, String> {
    let mut v = vec![expr(p, 0)?];
    while p.at_op(",") {
        p.i += 1;
        v.push(expr(p, 0)?);
    }
    Ok(v)
}

/// `e, e, …` → `Json` unique (1) ou `List`.
pub(super) fn explist1(p: &mut P) -> Result<Json, String> {
    let mut v = explist(p)?;
    Ok(if v.len() == 1 { v.pop().unwrap() }
        else { obj("List", &[("elts", Json::Arr(v))]) })
}

pub(super) fn expr(p: &mut P, min: u8) -> Result<Json, String> {
    let mut l = un_atom(p)?;
    loop {
        p.nl();
        let Some((lbp, rbp, k)) = bp(p) else { break };
        if lbp < min {
            break;
        }
        p.i += 1;
        l = apply(k, l, expr(p, rbp)?);
    }
    Ok(l)
}

/// Unaire `not`/`-`/`#`/`~` ou atome+postfixe.
fn un_atom(p: &mut P) -> Result<Json, String> {
    p.nl();
    if p.kw("not") {
        p.i += 1;
        let v = expr(p, 21)?;
        return Ok(obj("UnOp", &[("op", js("Not")), ("v", v)]));
    }
    if p.at_op("-") {
        p.i += 1;
        let v = expr(p, 21)?;
        return Ok(obj("UnOp", &[("op", js("USub")), ("v", v)]));
    }
    if p.at_op("#") {
        p.i += 1;
        return Ok(ncall("len", vec![expr(p, 21)?]));
    }
    if p.at_op("~") {
        p.i += 1;
        let v = expr(p, 21)?;
        return Ok(ncall("bxor", vec![v, jn(-1.0)]));
    }
    suffixed(p)
}

/// Atom → then suffixes `.x` `[e]` `(…)` `:m(…)` `"s"` `{…}`.
pub(super) fn suffixed(p: &mut P) -> Result<Json, String> {
    p.nl();
    let mut v = super::lpe2::atom(p)?;
    loop {
        p.nl();
        if p.at_op(".") {
            p.i += 1;
            let T::Id(n) = p.bump() else {
                return Err(juv_rt::terr!("ident expected after `.`", "ident après `.` attendu"));
            };
            // `string.format`/`math.pi`… — tables de modules
            // Lua routées sur les builtins (B22).
            if super::pyexpr::tag(&v) == "Name" {
                if let Some(r) = super::lmod::member(
                    super::pyexpr::s(&v, "id"), &n) {
                    v = r;
                    continue;
                }
            }
            v = ncall("jget",
                vec![v, obj("Const", &[("v", Json::Str(n))])]);
        } else if p.at_p(b'[') {
            p.i += 1;
            let s = expr(p, 0)?;
            if !p.at_p(b']') {
                return Err(juv_rt::terr!("`]` expected", "`]` attendu"));
            }
            p.i += 1;
            v = ncall("lget", vec![v, s]);
        } else if p.at_op(":") {
            p.i += 1;
            let T::Id(m) = p.bump() else {
                return Err(juv_rt::terr!("method expected after `:`", "méthode après `:` attendue"));
            };
            let mut a = super::lpe2::call_args(p)?;
            a.insert(0, v.clone());
            v = call(ncall("jget",
                vec![v, obj("Const", &[("v", Json::Str(m))])]), a);
        } else if p.at_op("(") || matches!(p.peek(), T::Str(_) | T::P(b'{')) {
            v = call(v, super::lpe2::call_args(p)?);
        } else {
            return Ok(v);
        }
    }
}
