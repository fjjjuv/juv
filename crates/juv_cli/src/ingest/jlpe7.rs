//! Statement-expression Julia (T3) — `cible = v`, `op=`,
//! définition courte `f(x)=e`, `lset`/`jset` (extraits `jlpe`).

use super::jlp::P;
use super::jsj::*;
use juv_eval::json_parse::Json;

/// Statement-expression : `cible = v` / `cible op= v` / appel.
/// Cibles `lget`/`jget` (émises par le postfixe) → `lset`/`jset`
/// (pattern `lps3` : `ExprStmt` enveloppant le call).
pub fn stmt(p: &mut P) -> Result<Json, String> {
    let e = super::jlpe::expr(p, 0)?;
    let a = ["=", "+=", "-=", "*=", "/=", "%=", "^=", "&=", "|="];
    let Some(op) = a.iter().find(|o| p.at_op(*o)) else {
        return Ok(obj("ExprStmt", &[("v", e)]));
    };
    p.i += 1;
    // `f(x, y) = e` — définition courte (Call sur Name → Fn).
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
        // — `a[i] op= v` passe par `lset(a,i,lget(a,i) op v)`).
        let b = match op.trim_end_matches('=') {
            "+" => "Add",
            "-" => "Sub",
            "*" => "Mult",
            "/" => "Div",
            "%" => "Mod",
            "^" => "Pow",
            "&" => "BitAnd",
            "|" => "BitOr",
            o => return Err(format!("op= `{o}` non supporté")),
        };
        return setter(e.clone(), bin(e, b, v));
    }
    setter(e, v)
}

/// `f(a, b)` (Call sur Name) → (nom, args `Json::Str`) si tous
/// les args sont des `Name` — sinon None (assign ordinaire).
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

/// Extrait le `Call` lget/jget → (nom set, args).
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
/// `lset`/`jset(recv, k, v)` — même règle que le front Lua.
fn setter(e: Json, v: Json) -> Result<Json, String> {
    use super::pyexpr::tag;
    if tag(&e) == "Name" {
        return Ok(obj("Assign", &[("tg", Json::Arr(vec![e])), ("v", v)]));
    }
    if let Some((set, mut a)) = set_of(&e) {
        a.push(v);
        return Ok(obj("ExprStmt", &[("v", call(name(set), a))]));
    }
    Err("cible d'assignation attendue".into())
}
