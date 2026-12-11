//! Statement-expression Julia (T3) — `cible = v`, `op=`,
//! définition courte `f(x)=e`, `lset`/`jset` (extraits `jlpe`).

use super::jlp::P;
use super::jsj::*;
use juv_eval::json_parse::Json;

/// Statement-expression: `target = v` / `target op= v` / call.
/// `lget`/`jget` targets (emitted by postfix) → `lset`/`jset`
/// (`lps3` pattern: `ExprStmt` wrapping the call).
pub fn stmt(p: &mut P) -> Result<Json, String> {
    let e = super::jlpe::expr(p, 0)?;
    let a = ["=", "+=", "-=", "*=", "/=", "%=", "^=", "&=", "|="];
    let Some(op) = a.iter().find(|o| p.at_op(*o)) else {
        return Ok(obj("ExprStmt", &[("v", e)]));
    };
    p.i += 1;
    // `f(x, y) = e` — short definition (Call on Name → Fn).
    if *op == "=" {
        if let Some((n, a)) = short_fn(&e) {
            let v = super::jlpe::expr(p, 0)?;
            return Ok(super::jlps3::fn_(&n, a, vec![], Json::Null,
                vec![obj("Return", &[("v", v)])]));
        }
    }
    let v = super::jlpe::expr(p, 0)?;
    if *op != "=" {
        // `x op= v` → `x = x op v` via Assign (cible Name seule
        // — `a[i] op= v` goes through `lset(a,i,lget(a,i) op v)`).
        let b = match op.trim_end_matches('=') {
            "+" => "Add",
            "-" => "Sub",
            "*" => "Mult",
            "/" => "Div",
            "%" => "Mod",
            "^" => "Pow",
            "&" => "BitAnd",
            "|" => "BitOr",
            o => return Err(juv_rt::terr!("op= `{o}` not supported", "op= `{o}` non supporté")),
        };
        return setter(e.clone(), bin(e, b, v));
    }
    setter(e, v)
}

/// `f(a, b)` (Call on Name) → (name, `Json::Str` args) if all
/// args are `Name`s — else None (ordinary assign).
fn short_fn(e: &Json) -> Option<(String, Vec<Json>)> {
    use super::pyexpr::{arr, s, tag};
    if tag(e) != "Call" {
        return None;
    }
    let f = super::pyexpr::get(e, "f")?;
    if tag(f) != "Name" {
        return None;
    }
    let mut a = vec![];
    for x in arr(e, "a") {
        if tag(x) == "Name" {
            a.push(js(s(x, "id")));
        } else {
            return None;
        }
    }
    Some((s(f, "id").to_string(), a))
}

/// Extracts the lget/jget `Call` → (set name, args).
fn set_of(e: &Json) -> Option<(&'static str, Vec<Json>)> {
    use super::pyexpr::{arr, s, tag};
    let f = super::pyexpr::get(e, "f").unwrap_or(&Json::Null);
    let set = match (tag(e), s(f, "id")) {
        ("Call", "jget") => "jset",
        ("Call", "lget") => "lset",
        _ => return None,
    };
    Some((set, arr(e, "a").to_vec()))
}

/// `e = v` : Name → `Assign` ; `lget`/`jget` → `ExprStmt` call
/// `lset`/`jset(recv, k, v)` — same rule as the Lua front.
fn setter(e: Json, v: Json) -> Result<Json, String> {
    use super::pyexpr::tag;
    if tag(&e) == "Name" {
        return Ok(obj("Assign", &[("tg", Json::Arr(vec![e])), ("v", v)]));
    }
    if let Some((set, mut a)) = set_of(&e) {
        a.push(v);
        return Ok(obj("ExprStmt", &[("v", call(name(set), a))]));
    }
    Err(juv_rt::terr!("assignment target expected", "cible d'assignation attendue"))
}
