//! JS comma operator: `(e1, e2, …)` — operands are evaluated
//! in order, value = the last one (`jseq`).
//! Opérande `cexpr` : `expr` ou `a op= v` → walrus (cible nom
//! v0 — `a = b = c` droit-associatif via récursion).

use super::jse::expr;
use super::jsj::{bin, call, cmp, js, obj, P};
use juv_eval::json_parse::Json;

/// `expr` ou `a = v`/`a op= v` en position expression
/// → `Walrus(n, computed)` — read via the name itself.
pub fn cexpr(p: &mut P) -> Result<Json, String> {
    let e = expr(p)?;
    p.nl_before_cont();
    let ops = ["=", "+=", "-=", "*=", "/=", "%=", "**=", "&=", "|=",
        "^=", "<<=", ">>=", ">>>=", "||=", "&&=", "??="];
    let Some(op) = ops.iter().find(|o| p.at_op(o)) else {
        return Ok(e);
    };
    if super::pyexpr::tag(&e) != "Name" {
        return Err(juv_rt::terr!("assign in expression: name target expected", "assign en expression : cible nom attendue"));
    }
    p.i += 1;
    p.nl();
    let v = cexpr(p)?; // `a = b = c` droit-associatif
    let id = js(super::pyexpr::s(&e, "id"));
    let n = obj("Const", &[("v", Json::Null)]);
    Ok(obj("Walrus", &[("n", id), ("v", match *op {
        "=" => v,
        "||=" | "&&=" => obj("BoolOp", &[
            ("op", js(if *op == "||=" { "Or" } else { "And" })),
            ("vals", Json::Arr(vec![e, v]))]),
        "??=" => obj("IfExp", &[
            ("test", cmp(e.clone(), "IsNot", n)), ("b", e), ("o", v)]),
        _ => bin(e, match *op {
            "+=" => "Add", "-=" => "Sub", "*=" => "Mult",
            "/=" => "Div", "%=" => "Mod", "**=" => "Pow",
            "&=" => "BitAnd", "|=" => "BitOr", "^=" => "BitXor",
            "<<=" => "LShift", ">>=" => "RShift", _ => "URShift",
        }, v),
    })]))
}

/// `(e1, e2, …)` → `jseq(e1, e2, …)` (1 operand → itself).
pub fn seq(p: &mut P) -> Result<Json, String> {
    let mut es = vec![cexpr(p)?];
    while p.at_op(",") {
        p.i += 1;
        p.nl();
        es.push(cexpr(p)?);
    }
    Ok(if es.len() == 1 {
        es.pop().unwrap()
    } else {
        call(super::jsj::name("jseq"), es)
    })
}
