//! Rust `expr;`: `=`/`op=` detected after the expression;
//! cible `attr`/`Sub`/`Name` directe, `jget(…)` → `jset`.

use super::jsj::{assign, aug, bin, call, name, obj};
use super::jsl::T;
use super::rc::P;
use juv_eval::json_parse::Json;

/// `e ;` — `=`/`op=` detected after the expression.
pub fn expr_stmt(p: &mut P) -> Result<Vec<Json>, String> {
    assign_stmt(p)
}

/// `l op= e` / `l = e` / `e` — cible `attr`/`Sub`/`Name`/`jget`.
pub fn assign_stmt(p: &mut P) -> Result<Vec<Json>, String> {
    let l = super::rce::expr(p)?;
    p.nl();
    if let T::Op(o) = p.peek().clone() {
        if matches!(o, "=" | "+=" | "-=" | "*=" | "/=" | "%=" | "&="
            | "|=" | "^=" | "<<=" | ">>=")
        {
            p.i += 1;
            let v = super::rce::expr(p)?;
            p.semi();
            return Ok(vec![to_assign(l, &o, v)?]);
        }
    }
    p.semi();
    Ok(vec![obj("ExprStmt", &[("v", l)])])
}

/// `=`→Assign, `op=`→Aug ; cible `jget(…)` → `jset`.
fn to_assign(l: Json, o: &str, v: Json) -> Result<Json, String> {
    let pe = super::pyexpr::get;
    let is_jget = |e: &Json| -> Option<Vec<Json>> {
        if super::pyexpr::tag(e) != "Call" {
            return None;
        }
        let f = pe(e, "f").unwrap_or(&Json::Null);
        if super::pyexpr::s(f, "id") != "jget" {
            return None;
        }
        if let Json::Arr(a) = pe(e, "a").unwrap_or(&Json::Null) {
            return Some(a.clone());
        }
        None
    };
    if o == "=" {
        if let Some(mut a) = is_jget(&l) {
            a.push(v);
            return Ok(obj("ExprStmt",
                &[("v", call(name("jset"), a))]));
        }
        return Ok(assign(l, v));
    }
    let op = match o {
        "+=" => "Add", "-=" => "Sub", "*=" => "Mult", "/=" => "Div",
        "%=" => "Mod", "&=" => "BitAnd", "|=" => "BitOr",
        "^=" => "BitXor", "<<=" => "LShift", ">>=" => "RShift",
        _ => return Err(format!("assignation `{o}` inconnue")),
    };
    if let Some(mut a) = is_jget(&l) {
        a.push(bin(l, op, v));
        return Ok(obj("ExprStmt",
            &[("v", call(name("jset"), a))]));
    }
    if super::pyexpr::tag(&l) == "Attr" {
        return Ok(assign(l.clone(), bin(l, op, v)));
    }
    Ok(aug(l, op, v))
}
