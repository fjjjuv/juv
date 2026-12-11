//! Expressions Python → `Json` pyast (X1) : lambda/walrus → ifexp
//! → or/and/not → compare. Niveaux bitwise/arith/unary/postfix
//! et atomes : `pypexpr2.rs`.

use super::pyp::{a, o, s, P};
use juv_eval::json_parse::Json;

/// `test[, test]*` (`*x` compris) — `,` terminal → tuple `List`.
pub fn testlist(p: &mut P) -> Result<Json, String> {
    let mut xs = vec![expr_or_star(p)?];
    let mut tail = false;
    while p.is_op(",") {
        p.i += 1;
        if p.at_eol() || p.is_op(")") || p.is_op("]") || p.is_op("=") {
            tail = true;
            break;
        }
        xs.push(expr_or_star(p)?);
    }
    if xs.len() == 1 && !tail {
        Ok(xs.into_iter().next().unwrap())
    } else {
        Ok(o(&[("t", s("List")), ("elts", a(xs))]))
    }
}

fn expr_or_star(p: &mut P) -> Result<Json, String> {
    if p.eat_op("*") {
        let v = expr(p)?;
        return Ok(o(&[("t", s("Star")), ("v", v)]));
    }
    expr(p)
}

/// expr := lambda | `x := expr` | ifexp.
pub fn expr(p: &mut P) -> Result<Json, String> {
    if p.is_id("lambda") {
        p.i += 1;
        let args = super::pypexpr5::params(p, false)?.0;
        let body = expr(p)?;
        return Ok(o(&[
            ("t", s("Lambda")),
            ("args", a(args.into_iter().map(|w| s(&w)).collect())),
            ("v", body),
        ]));
    }
    let e = ifexp(p)?;
    if p.is_op(":=") {
        p.i += 1;
        let v = expr(p)?;
        let name = match super::pyexpr::get(&e, "id") {
            Some(Json::Str(w)) => w.clone(),
            _ => return p.err(&juv_rt::terr!(":= requires a name on the left", ":= exige un nom à gauche")),
        };
        return Ok(o(&[("t", s("Walrus")), ("n", s(&name)), ("v", v)]));
    }
    Ok(e)
}

/// `b if test else o` (the `if` must be followed by an `else`).
fn ifexp(p: &mut P) -> Result<Json, String> {
    let b = orx(p)?;
    if p.is_id("if") {
        let save = p.i;
        p.i += 1;
        let test = orx(p)?;
        if p.eat_id("else") {
            let o2 = expr(p)?;
            return Ok(o(&[
                ("t", s("IfExp")),
                ("test", test),
                ("b", b),
                ("o", o2),
            ]));
        }
        p.i = save;
    }
    Ok(b)
}

/// Niveau `or` — aussi itérateur/cond de compréhension (`pypexpr4`).
pub fn orx(p: &mut P) -> Result<Json, String> {
    let mut vals = vec![and(p)?];
    while p.eat_id("or") {
        vals.push(and(p)?);
    }
    Ok(fold_bools("Or", vals))
}
fn and(p: &mut P) -> Result<Json, String> {
    let mut vals = vec![not(p)?];
    while p.eat_id("and") {
        vals.push(not(p)?);
    }
    Ok(fold_bools("And", vals))
}
fn fold_bools(op: &str, vals: Vec<Json>) -> Json {
    if vals.len() == 1 {
        vals.into_iter().next().unwrap()
    } else {
        o(&[("t", s("BoolOp")), ("op", s(op)), ("vals", a(vals))])
    }
}

fn not(p: &mut P) -> Result<Json, String> {
    if p.eat_id("not") {
        let v = not(p)?;
        return Ok(o(&[("t", s("UnOp")), ("op", s("Not")), ("v", v)]));
    }
    cmpx(p)
}

/// Chained: `a < b <= c` → flat `ops`/`cs`; `is not`/`not in`.
pub fn cmpx(p: &mut P) -> Result<Json, String> {
    let l = super::pypexpr2::bit_level(p, 0)?;
    let (mut ops, mut cs) = (Vec::new(), Vec::new());
    loop {
        let (op, skip) = if p.is_id("is") {
            if p.is_id2("not") { ("IsNot", 2) } else { ("Is", 1) }
        } else if p.is_id("in") {
            ("In", 1)
        } else if p.is_id("not") && p.is_id2("in") {
            ("NotIn", 2)
        } else {
            match p.at() {
                super::pytok::T::Op("==") => ("Eq", 1),
                super::pytok::T::Op("!=") => ("NotEq", 1),
                super::pytok::T::Op("<") => ("Lt", 1),
                super::pytok::T::Op("<=") => ("LtE", 1),
                super::pytok::T::Op(">") => ("Gt", 1),
                super::pytok::T::Op(">=") => ("GtE", 1),
                _ => break,
            }
        };
        p.i += skip;
        ops.push(s(op));
        cs.push(super::pypexpr2::bit_level(p, 0)?);
    }
    if ops.is_empty() {
        Ok(l)
    } else {
        Ok(o(&[
            ("t", s("Compare")),
            ("l", l),
            ("ops", a(ops)),
            ("cs", a(cs)),
        ]))
    }
}
