//! C 표현식 Pratt 파서 → Json AST-Python.
//! `||`/`&&` → `BoolOp`, 비트 연산(`& | ^ << >> ~`) → Juv 비트
//! builtin 노드, `?:` → `IfExp`, `++`/`--`(이름 한정) →
//! `__walrus` 기반 값-식, 캐스트/`&`/`*` → 피연산자 통과.
//! 원자/후위/대입문 → `cce2`.

use super::cc::P;
use super::jsj::{bin, cmp, js, obj};
use super::jsl::T;
use juv_eval::json_parse::Json;

/// 연산자 우선순위(낮을수록 느슨) — `?:`는 그 아래 단계.
fn prec(o: &str) -> i32 {
    match o {
        "||" => 1,
        "&&" => 2,
        "|" => 3,
        "^" => 4,
        "&" => 5,
        "==" | "!=" => 6,
        "<" | "<=" | ">" | ">=" => 7,
        "<<" | ">>" => 8,
        "+" | "-" => 9,
        "*" | "/" | "%" => 10,
        _ => 0,
    }
}

fn op_prec(t: &T) -> i32 {
    if let T::Op(o) = t { prec(o) } else { 0 }
}

pub fn expr(p: &mut P) -> Result<Json, String> {
    let c = binary(p, 1)?;
    if !p.at_op("?") {
        return Ok(c);
    }
    p.i += 1;
    let a = expr(p)?;
    p.op(":")?;
    let b = expr(p)?;
    Ok(obj("IfExp", &[("b", a), ("test", c), ("o", b)]))
}

fn binary(p: &mut P, min: i32) -> Result<Json, String> {
    let mut l = unary(p)?;
    loop {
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

/// 단항 + 후위. `++`/`--`는 이름에만 허용 → `__walrus` 식.
fn unary(p: &mut P) -> Result<Json, String> {
    p.nl();
    if p.at_op("-") {
        p.i += 1;
        return Ok(obj("UnOp", &[("op", js("USub")), ("v", unary(p)?)]));
    }
    if p.at_op("+") || p.at_op("*") || p.at_op("&") {
        p.i += 1;
        return unary(p);
    }
    if p.at_op("!") {
        p.i += 1;
        return Ok(obj("UnOp", &[("op", js("Not")), ("v", unary(p)?)]));
    }
    if p.at_op("~") {
        p.i += 1;
        return Ok(obj("UnOp", &[("op", js("Invert")), ("v", unary(p)?)]));
    }
    if p.at_op("++") || p.at_op("--") {
        let up = p.at_op("++");
        p.i += 1;
        let T::Id(n) = p.bump() else {
            return Err(juv_rt::terr!("prefix ++/-- requires a variable", "++/-- préfixe exige une variable"));
        };
        return Ok(super::cce2::walrus(&n, up, false));
    }
    if p.at_p(b'(') && type_ahead(p) {
        // `(T)e` 캐스트 → 피연산자 통과.
        p.i += 1;
        super::ccd::skip_type(p)?;
        while p.at_op("*") {
            p.i += 1;
        }
        p.p(b')')?;
        return unary(p);
    }
    let a = super::cce2::atom(p)?;
    super::cce2::postfix(p, a)
}

/// `(` 다음이 선언형 타입 시퀀스인지 미리 본다 (캐스트 vs 그룹).
fn type_ahead(p: &P) -> bool {
    if !p.at_p(b'(') {
        return false;
    }
    let mut q = p.i + 1;
    loop {
        match p.t.get(q) {
            Some(T::Id(s)) if super::ccd::type_word(s) => q += 1,
            Some(T::Op("*")) => q += 1,
            _ => break,
        }
    }
    matches!(p.t.get(q), Some(T::P(c)) if *c == b')')
        && q > p.i + 1
}
