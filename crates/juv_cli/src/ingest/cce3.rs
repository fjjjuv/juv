//! C 대입/표현문 — `=`/`op=`/`++`/`--` statement. `jget` 목표는
//! `jset(recv, "k", v)` 호출로, `Sub` 목표는 그대로 `Assign`.

use super::cc::P;
use super::jsj::{assign, aug, call, name, obj};
use super::jsl::T;
use juv_eval::json_parse::Json;

/// `e;` — `name op= e`/`name++` 선행 감지 후 일반 expr 대입.
pub fn expr_stmt(p: &mut P) -> Result<Vec<Json>, String> {
    assign_stmt(p, true)
}

/// `for`-init/step에서도 쓰는 대입·표현문. `want_semi`는 문서용
/// (세미콜론은 항상 다음 `semi()`가 소비).
pub fn assign_stmt(p: &mut P, want_semi: bool) -> Result<Vec<Json>, String> {
    let _ = want_semi;
    p.nl();
    if let T::Id(n) = p.peek().clone() {
        if let T::Op(o) = p.at(1).clone() {
            match o {
                "++" | "--" => {
                    p.i += 2;
                    return Ok(vec![super::ccs::incdec(&name(&n), o == "++")]);
                }
                "=" | "+=" | "-=" | "*=" | "/=" | "%=" | "&=" | "|="
                | "^=" | "<<=" | ">>=" => {
                    p.i += 2;
                    let v = super::cce::expr(p)?;
                    return Ok(vec![to_assign(name(&n), o, v)?]);
                }
                _ => {}
            }
        }
    }
    let l = super::cce::expr(p)?;
    p.nl();
    if let T::Op(o) = p.peek().clone() {
        if matches!(o, "=" | "+=" | "-=" | "*=" | "/=" | "%=" | "&="
            | "|=" | "^=" | "<<=" | ">>=")
        {
            p.i += 1;
            let v = super::cce::expr(p)?;
            return Ok(vec![to_assign(l, &o, v)?]);
        }
    }
    Ok(vec![obj("ExprStmt", &[("v", l)])])
}

/// 대입 노드 생성: `=`→Assign, `op=`→Aug. `jget` 목표→`jset`.
fn to_assign(l: Json, o: &str, v: Json) -> Result<Json, String> {
    let pe = super::pyexpr::get;
    let jset = |extra: Json| -> Result<Json, String> {
        // `jget(recv, "k")` → `jset(recv, "k", v)` ExprStmt.
        let arr = pe(&l, "a").and_then(|a| if let Json::Arr(x) = a {
            Some(x.clone())
        } else {
            None
        }).unwrap_or_default();
        if arr.len() != 2 || super::pyexpr::tag(&l) != "Call"
            || super::pyexpr::s(pe(&l, "f").unwrap_or(&Json::Null), "id") != "jget"
        {
            return Err(juv_rt::terr!("not assignable", "cible non assignable"));
        }
        let mut args = arr;
        args.push(extra);
        Ok(obj("ExprStmt", &[("v", call(name("jset"), args))]))
    };
    if o == "=" {
        return Ok(if super::pyexpr::tag(&l) == "Call" {
            jset(v)?
        } else {
            assign(l, v)
        });
    }
    let op = match o {
        "+=" => "Add", "-=" => "Sub", "*=" => "Mult", "/=" => "Div",
        "%=" => "Mod", "&=" => "BitAnd", "|=" => "BitOr",
        "^=" => "BitXor", "<<=" => "LShift", ">>=" => "RShift",
        _ => return Err(juv_rt::terr!("assignment operator `{o}` not supported", "opérateur d'affectation `{o}` non supporté")),
    };
    if super::pyexpr::tag(&l) == "Call" {
        // `s.f += e` → `s.f = jadd`류 대신 load-op-store가 필요 → 거부.
        return Err(juv_rt::terr!("member compound-assign `op=` not supported (v0)", "`op=` composé sur membre non supporté (v0)"));
    }
    Ok(aug(l, op, v))
}
