//! Opérateurs infixes Julia (T3) + `isa` — extraits `jlpe3`
//! (≤150).

use super::jlp::P;
use super::jsj::*;
use juv_eval::json_parse::Json;

/// Infix operator → Json node (Julia `//` ≈ `Div` v0 —
/// rationnel non supporté ; `.x` broadcast).
pub fn infix(_p: &mut P, l: &mut Json, o: &str, r: Json) -> Result<Json, String> {
    // `l .op r` — Julia broadcast: native n_add/n_mul, else
    // `map(lambda __e: __e op r, l)` (list ∘ scalaire v0).
    if let Some(b) = o.strip_prefix('.') {
        return Ok(match b {
            "+" => call(name("n_add"), vec![l.clone(), r]),
            "*" => call(name("n_mul"), vec![l.clone(), r]),
            o2 => {
                let x = name("__e");
                let body = match o2 {
                    "-" => bin(x, "Sub", r), "/" | "//" => bin(x, "Div", r),
                    "%" => bin(x, "Mod", r), "^" => bin(x, "Pow", r),
                    ">" => cmp(x, "Gt", r), "<" => cmp(x, "Lt", r),
                    ">=" => cmp(x, "GtE", r), "<=" => cmp(x, "LtE", r),
                    "==" => cmp(x, "Eq", r), "!=" => cmp(x, "NotEq", r),
                    _ => return Err(juv_rt::terr!("broadcast `{o}` not supported", "broadcast `{o}` non supporté")),
                };
                call(name("map"), vec![obj("Lambda", &[
                    ("args", Json::Arr(vec![js("__e")])),
                    ("v", body)]), l.clone()])
            }
        });
    }
    Ok(match o {
        "+" => bin(l.clone(), "Add", r),
        "-" => bin(l.clone(), "Sub", r),
        "*" => bin(l.clone(), "Mult", r),
        "/" | "//" => bin(l.clone(), "Div", r),
        "%" => bin(l.clone(), "Mod", r),
        "^" => bin(l.clone(), "Pow", r),
        "|" => bin(l.clone(), "BitOr", r),
        "&" => bin(l.clone(), "BitAnd", r),
        "<<" => bin(l.clone(), "LShift", r),
        ">>" => bin(l.clone(), "RShift", r),
        "&&" => obj("BoolOp", &[("op", js("And")),
            ("vals", Json::Arr(vec![l.clone(), r]))]),
        "||" => obj("BoolOp", &[("op", js("Or")),
            ("vals", Json::Arr(vec![l.clone(), r]))]),
        c => {
            let op = match c {
                "==" | "===" => "Eq",
                "!=" | "!==" => "NotEq",
                "<" => "Lt",
                "<=" => "LtE",
                ">" => "Gt",
                ">=" => "GtE",
                _ => return Err(juv_rt::terr!("op `{o}` not supported", "op `{o}` non supporté")),
            };
            cmp(l.clone(), op, r)
        }
    })
}

/// `x isa T` — `type(x) == "int"`-style (Julia `isa` infixe).
pub fn isa(l: Json, ty: &str) -> Json {
    let t = match ty {
        "Int" | "Int64" | "Int32" | "Integer" => "int",
        "Float64" | "Float32" | "AbstractFloat" | "Real" => "float",
        "String" | "AbstractString" | "Char" => "str",
        "Bool" => "bool",
        "Vector" | "Array" | "Tuple" => "list",
        "Dict" | "AbstractDict" => "dict",
        "Set" | "AbstractSet" => "set",
        "Function" => "fn",
        "Nothing" => "none",
        t => t,
    };
    cmp(call(name("type"), vec![l]), "Eq",
        obj("Const", &[("v", js(t))]))
}
