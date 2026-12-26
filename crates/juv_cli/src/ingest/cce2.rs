//! C 원자/후위 표현식과 expression-statement.
//! `a[i]` → `Sub`, `s.f`/`p->f` → `jget`(struct=dict), `f(…)` →
//! `Call` (`printf`→`cprintf`, `puts`→`print`, `putchar`→
//! `cprintf("%c",…)`, `scanf`/`malloc` 등 → 거부). 대입 우변
//! `=`/`op=` → `Assign`/`Aug` (`Sub` 목표는 그대로, `jget` 목표는
//! `jset` 호출로 바꿈).

use super::cc::P;
use super::jsj::{bin, js};
use super::jsj::{call, name, obj};
use super::jsl::T;
use juv_eval::json_parse::Json;

/// 원자: 숫자/문자열/`NULL`/`true`/`false`/이름/`(expr)`.
/// 인접 문자열 리터럴 `"a" "b"`는 C처럼 이어 붙인다.
pub(super) fn atom(p: &mut P) -> Result<Json, String> {
    p.nl();
    match p.bump() {
        T::Num(x) => Ok(super::clx::jnc(x)),
        T::Str(mut s) => {
            loop {
                p.nl();
                if let T::Str(t) = p.peek() {
                    s.push_str(t);
                    p.i += 1;
                } else {
                    break;
                }
            }
            Ok(obj("Const", &[("v", Json::Str(s))]))
        }
        T::Id(n) => Ok(match n.as_str() {
            "NULL" | "nullptr" => obj("Const", &[("v", Json::Null)]),
            "true" => obj("Const", &[("v", Json::Bool(true))]),
            "false" => obj("Const", &[("v", Json::Bool(false))]),
            "sizeof" => return Err(juv_rt::terr!("`sizeof` not supported (C v0)", "`sizeof` non supporté (C v0)")),
            _ => name(&n),
        }),
        T::P(c) if c == b'(' => {
            let e = super::cce::expr(p)?;
            p.p(b')')?;
            Ok(e)
        }
        t => Err(juv_rt::terr!("C cannot start an expression: {t:?}", "C : début d'expression impossible : {t:?}")),
    }
}

/// 후위: `()` 호출, `[]` 첨자, `.`/`->` 멤버(`jget`), `++`/`--`.
pub(super) fn postfix(p: &mut P, mut v: Json) -> Result<Json, String> {
    loop {
        p.nl();
        if p.at_p(b'(') {
            p.i += 1;
            let mut a = vec![];
            while !p.at_p(b')') {
                a.push(super::cce::expr(p)?);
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
            let s = super::cce::expr(p)?;
            p.p(b']')?;
            v = obj("Sub", &[("v", v), ("s", s)]);
        } else if p.at_op(".") || p.at_op("->") {
            p.i += 1;
            let T::Id(m) = p.bump() else {
                return Err(juv_rt::terr!("member name expected", "nom de membre attendu"));
            };
            v = call(name("jget"), vec![v, cstr(&m)]);
        } else if p.at_op("++") || p.at_op("--") {
            let up = p.at_op("++");
            p.i += 1;
            let n = super::pyexpr::s(&v, "id").to_string();
            if super::pyexpr::tag(&v) != "Name" {
                return Err(juv_rt::terr!("postfix ++/-- requires a variable", "++/-- postfixe exige une variable"));
            }
            v = walrus(&n, up, true);
        } else {
            return Ok(v);
        }
    }
}

/// 호출 대상에 따른 라우팅 — libc 함수 → Juv 매핑.
fn call_of(_p: &P, f: Json, a: Vec<Json>) -> Result<Json, String> {
    if super::pyexpr::tag(&f) == "Name" {
        match super::pyexpr::s(&f, "id") {
            "printf" | "fprintf" | "sprintf" =>
                return Ok(call(name("cprintf"), a)),
            "puts" | "putchar" if a.len() == 1 => {
                if super::pyexpr::s(&f, "id") == "putchar" {
                    let mut b = vec![cstr("%c")];
                    b.extend(a);
                    return Ok(call(name("cprintf"), b));
                }
                return Ok(call(name("print"), a));
            }
            "scanf" | "malloc" | "calloc" | "realloc" | "free" =>
                return Err(juv_rt::terr!("`stdio`/`malloc` family not supported (v0)", "famille `stdio`/`malloc` non supportée (v0)")),
            _ => {}
        }
    }
    Ok(call(f, a))
}

pub(super) fn cstr(s: &str) -> Json {
    obj("Const", &[("v", Json::Str(s.into()))])
}

/// `__walrus("n", n ± 1)` — 전위는 그대로(새 값), 후위는 ∓1.
pub(super) fn walrus(n: &str, up: bool, post: bool) -> Json {
    let d = if up { "Add" } else { "Sub" };
    let w = obj("Walrus", &[("n", js(n)),
        ("v", bin(name(n), d, super::clx::jnc(1.0)))]);
    if !post {
        return w;
    }
    bin(w, if up { "Sub" } else { "Add" }, super::clx::jnc(1.0))
}
