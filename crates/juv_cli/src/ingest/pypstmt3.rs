//! `pypstmt` queue : expr_stmt (`=`, `+=`, `: ann`), cibles de
//! del/assign (`a, b` flattened), augmented-operators table.

use super::pyp::{a, n, o, s, P};
use super::pytok::T;
use juv_eval::json_parse::Json;

/// `from m import a, b as c, *` → `[["a",null],["b","c"],["*",null]]`.
/// Stops at EOL; unknown tokens are skipped (best effort).
pub fn from_names(p: &mut P) -> Vec<Json> {
    let mut names = Vec::new();
    if !p.eat_id("import") {
        return names;
    }
    while !p.at_eol() && !p.is_op(";") {
        if p.eat_op("*") {
            names.push(a(vec![s("*"), n()]));
        } else if let Ok(nm) = p.ident() {
            let alias = if p.eat_id("as") {
                p.ident().map(|x| s(&x)).unwrap_or_else(|_| n())
            } else {
                n()
            };
            names.push(a(vec![s(&nm), alias]));
        } else {
            // Token parasite (`(`, `)`…) : on saute, on continue.
            p.i += 1;
            continue;
        }
        if !p.eat_op(",") {
            break;
        }
    }
    names
}

/// `a, b` as target (del/assign) → flattened list if `List`.
pub fn targets(p: &mut P) -> Result<Vec<Json>, String> {
    let e = super::pypexpr::testlist(p)?;
    if super::pyexpr::tag(&e) == "List" {
        Ok(super::pyexpr::arr(&e, "elts").to_vec())
    } else {
        Ok(vec![e])
    }
}

/// `e = v` (chained `a = b = v`), `e += v`, `e: t = v`, lone expr.
pub fn expr_stmt(p: &mut P) -> Result<Json, String> {
    let e = super::pypexpr::testlist(p)?;
    if let Some(op) = aug_op(p) {
        p.i += 1;
        let v = super::pypexpr::testlist(p)?;
        return Ok(o(&[
            ("t", s("Aug")),
            ("tg", e),
            ("op", s(op)),
            ("v", v),
        ]));
    }
    if p.is_op(":") {
        p.i += 1;
        super::pypexpr::expr(p)?; // annotation jetée (pyast)
        let v = if p.eat_op("=") {
            super::pypexpr::testlist(p)?
        } else {
            o(&[("t", s("None"))])
        };
        return Ok(o(&[
            ("t", s("Assign")),
            ("tg", a(vec![e])),
            ("v", v),
        ]));
    }
    if p.is_op("=") {
        let mut tg = vec![e];
        while p.eat_op("=") {
            tg.push(super::pypexpr::testlist(p)?);
        }
        let v = tg.pop().unwrap();
        return Ok(o(&[("t", s("Assign")), ("tg", a(tg)), ("v", v)]));
    }
    Ok(o(&[("t", s("ExprStmt")), ("v", e)]))
}

/// `+= -= *= /= //= %= **= <<= >>= &= |= ^= @=` → nom d'op pyast.
fn aug_op(p: &P) -> Option<&'static str> {
    Some(match p.at() {
        T::Op("+=") => "Add",
        T::Op("-=") => "Sub",
        T::Op("*=") => "Mult",
        T::Op("/=") => "Div",
        T::Op("//=") => "FloorDiv",
        T::Op("%=") => "Mod",
        T::Op("**=") => "Pow",
        T::Op("<<=") => "LShift",
        T::Op(">>=") => "RShift",
        T::Op("&=") => "BitAnd",
        T::Op("|=") => "BitOr",
        T::Op("^=") => "BitXor",
        T::Op("@=") => "MatMult",
        _ => return None,
    })
}
