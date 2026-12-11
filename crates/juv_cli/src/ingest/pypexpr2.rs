//! Bottom of the expression chain (X1): bitwise/arith, unary
//! `+x -x ~x`, `await` (unwrap), `**` droite, postfix call/attr/
//! subscript — composite atoms in `pypexpr3.rs`.

use super::pyp::{a, o, s, P};
use super::pytok::T;
use juv_eval::json_parse::Json;

/// `|` `^` `&` `<<` `>>` `+` `-` `* / // % @` — table Pratt plate.
pub fn bit_level(p: &mut P, lv: usize) -> Result<Json, String> {
    const LV: &[&[&str]] = &[
        &["|", "BitOr"],
        &["^", "BitXor"],
        &["&", "BitAnd"],
        &["<<", "LShift", ">>", "RShift"],
        &["+", "Add", "-", "Sub"],
        &["*", "Mult", "/", "Div", "//", "FloorDiv", "%", "Mod", "@", "MatMult"],
    ];
    if lv >= LV.len() {
        return unary(p);
    }
    let mut l = bit_level(p, lv + 1)?;
    while let T::Op(o2) = p.at() {
        let Some(op) = LV[lv].chunks(2).find(|c| c[0] == *o2).map(|c| c[1])
        else {
            break;
        };
        p.i += 1;
        let r = bit_level(p, lv + 1)?;
        l = o(&[("t", s("BinOp")), ("op", s(op)), ("l", l), ("r", r)]);
    }
    Ok(l)
}

/// `+x -x ~x` → UAdd/USub/Invert ; `await x` → unwrap (pyast idem).
fn unary(p: &mut P) -> Result<Json, String> {
    if p.is_id("await") {
        p.i += 1;
        return unary(p);
    }
    let uop = match p.at() {
        T::Op("+") => Some("UAdd"),
        T::Op("-") => Some("USub"),
        T::Op("~") => Some("Invert"),
        _ => None,
    };
    if let Some(op) = uop {
        p.i += 1;
        let v = unary(p)?;
        return Ok(o(&[("t", s("UnOp")), ("op", s(op)), ("v", v)]));
    }
    power(p)
}

/// `x ** y` right-associative; the base is a postfix.
fn power(p: &mut P) -> Result<Json, String> {
    let base = postfix(p)?;
    if !p.is_op("**") {
        return Ok(base);
    }
    p.i += 1;
    let e = unary(p)?;
    Ok(o(&[
        ("t", s("BinOp")),
        ("op", s("Pow")),
        ("l", base),
        ("r", e),
    ]))
}

/// `f(x) x.a x[i]` chained after an atom.
fn postfix(p: &mut P) -> Result<Json, String> {
    let mut e = atom(p)?;
    loop {
        if p.is_op("(") {
            p.i += 1;
            let (args, kws) = super::pypexpr4::callargs(p)?;
            p.need_op(")")?;
            e = o(&[
                ("t", s("Call")),
                ("f", e),
                ("a", a(args)),
                ("k", a(kws)),
            ]);
        } else if p.is_op(".") {
            p.i += 1;
            let a2 = p.ident()?;
            e = o(&[("t", s("Attr")), ("v", e), ("a", s(&a2))]);
        } else if p.is_op("[") {
            p.i += 1;
            let sl = super::pypexpr4::subs(p)?;
            p.need_op("]")?;
            e = o(&[("t", s("Sub")), ("v", e), ("s", sl)]);
        } else {
            break;
        }
    }
    Ok(e)
}

/// Atome : const, nom, `(…)`, `[…]`, `{…}`, f-string, `yield`.
fn atom(p: &mut P) -> Result<Json, String> {
    match p.at().clone() {
        T::Num(v) => {
            p.i += 1;
            Ok(o(&[("t", s("Const")), ("v", Json::Num(v))]))
        }
        T::Str(v) => {
            p.i += 1;
            Ok(o(&[("t", s("Const")), ("v", Json::Str(v))]))
        }
        T::Fs(parts) => {
            p.i += 1;
            super::pypexpr5::fstr(p, &parts)
        }
        T::Id(w) => match w.as_str() {
            "True" => super::pyp::constj(p, Json::Bool(true)),
            "False" => super::pyp::constj(p, Json::Bool(false)),
            "None" => super::pyp::constj(p, Json::Null),
            "yield" => {
                p.i += 1;
                if p.eat_id("from") {
                    let v = p.expr()?;
                    return Ok(o(&[("t", s("YieldFrom")), ("v", v)]));
                }
                let v = if p.at_eol()
                    || p.is_op(")")
                    || p.is_op("]")
                    || p.is_op("}")
                {
                    o(&[("t", s("None"))])
                } else {
                    super::pypexpr::testlist(p)?
                };
                Ok(o(&[("t", s("Yield")), ("v", v)]))
            }
            _ => {
                p.i += 1;
                Ok(o(&[("t", s("Name")), ("id", s(&w))]))
            }
        },
        T::Op("(") => super::pypexpr3::paren(p),
        T::Op("[") => super::pypexpr3::bracket(p),
        T::Op("{") => super::pypexpr3::brace(p),
        T::Op("...") => p.err(&juv_rt::terr!("`...` not supported", "`...` non supporté")),
        _ => p.err(&juv_rt::terr!("expression expected", "expression attendue")),
    }
}
