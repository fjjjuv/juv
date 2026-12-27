//! `T f( params )`의 파라미터 목록과 본문 — 프로토타입(`;`)은
//! 방출 없음, `{B}` → `Fn` 노드. `main` → `p.has_main`.

use super::cc::P;
use super::ccd::skip_type;
use super::jsj::obj;
use super::jsl::T;
use juv_eval::json_parse::Json;

/// `f( params )` 이후: `;` 프로토타입 → 생략, `{` → `Fn` 방출.
pub fn func_rest(p: &mut P, n: &str, mut out: Vec<Json>)
    -> Result<Vec<Json>, String>
{
    p.i += 1;
    let mut args: Vec<Json> = vec![];
    let mut idx = 0;
    loop {
        p.nl();
        if p.at_p(b')') {
            p.i += 1;
            break;
        }
        if p.kw("void") && matches!(p.at(1), T::P(c) if *c == b')') {
            p.i += 2;
            break;
        }
        skip_type(p)?;
        while p.at_op("*") {
            p.i += 1;
        }
        let arg = if let T::Id(a) = p.bump() { a } else { format!("_a{idx}") };
        idx += 1;
        while p.at_p(b'[') {
            p.i += 1;
            if !p.at_p(b']') {
                super::cce::expr(p)?;
            }
            p.p(b']')?;
        }
        args.push(super::jsj::js(&arg));
        p.nl();
        if p.at_op(",") {
            p.i += 1;
        } else {
            p.p(b')')?;
            break;
        }
    }
    p.nl();
    if !p.at_p(b'{') {
        return Ok(out); // 프로토타입 — 방출 없음
    }
    p.i += 1;
    let b = super::ccs::block(p)?;
    if n == "main" {
        p.has_main = true;
    }
    out.push(obj("Fn", &[
        ("name", super::jsj::js(n)),
        ("args", Json::Arr(args)),
        ("defs", Json::Arr(vec![])),
        ("decs", Json::Arr(vec![])),
        ("body", Json::Arr(b)),
    ]));
    Ok(out)
}

/// `{ T f; T g; }` 본문의 필드 이름만 모은다 (배열 차원은 건너뜀).
pub fn struct_fields(p: &mut P) -> Result<Vec<String>, String> {
    let mut fs = vec![];
    while !p.at_p(b'}') {
        p.nl();
        if matches!(p.peek(), T::Eof) {
            return Err(juv_rt::terr!("struct body unterminated", "corps de struct non terminé"));
        }
        skip_type(p)?;
        // `int x, y;` — 같은 타입의 declarator 나열.
        loop {
            while p.at_op("*") {
                p.i += 1;
            }
            if let T::Id(f) = p.bump() {
                fs.push(f);
            }
            while p.at_p(b'[') {
                p.i += 1;
                if !p.at_p(b']') {
                    super::cce::expr(p)?;
                }
                p.p(b']')?;
            }
            p.nl();
            if p.at_op(",") {
                p.i += 1;
            } else {
                p.op(";")?;
                break;
            }
        }
    }
    p.i += 1;
    Ok(fs)
}

