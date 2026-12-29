//! Statements Python → `Json` pyast (X1) : dispatch `stmt`
//! (simple/compound), `small` (return/raise/assert/del/global/
//! import/pass/break/continue/yield), expr_stmt (assign/aug/ann).
//! Compound : `pypstmt2.rs` ; patterns match : `pypat.rs`.

use super::pyp::{a, n, o, s, P};
use super::pytok::T;
use juv_eval::json_parse::Json;

/// Une ligne logique : compound, ou `small (; small)* ;? Nl`.
pub fn stmt(p: &mut P) -> Result<Json, String> {
    if p.is_op("@") {
        return super::pypstmt2::deco(p, Vec::new());
    }
    if let T::Id(w) = p.at().clone() {
        match w.as_str() {
            "def" | "class" | "if" | "while" | "for" | "try" | "with" => {
                return super::pypstmt2::compound(p, w.as_str(), Vec::new());
            }
            "async" if p.is_id2("def") => {
                p.i += 1;
                return super::pypstmt2::compound(p, "def", Vec::new());
            }
            "async" => return p.err(&juv_rt::terr!("async for/with not supported", "async for/with non supporté")),
            "match" => {
                let save = p.i;
                match super::pypstmt4::match_stmt(p) {
                    Ok(j) => return Ok(j),
                    Err(_) => p.i = save, // `match = 5` etc.
                }
            }
            _ => {}
        }
    }
    // simple_stmt: `;`-separated smalls
    let mut last = small(p)?;
    while p.is_op(";") && !matches!(p.at2(), T::Nl | T::Ded | T::Eof) {
        p.i += 1;
        last = small(p)?;
    }
    if p.is_op(";") {
        p.i += 1;
    }
    if p.at() == &T::Nl {
        p.i += 1;
    }
    Ok(last)
}

/// Small statement (no compound, no trailing Nl).
pub fn small(p: &mut P) -> Result<Json, String> {
    if let T::Id(w) = p.at().clone() {
        let j = match w.as_str() {
            "return" => {
                p.i += 1;
                let v = if p.at_eol() || p.is_op(";") {
                    n()
                } else {
                    super::pypexpr::testlist(p)?
                };
                o(&[("t", s("Return")), ("v", v)])
            }
            "raise" => {
                p.i += 1;
                let v = if p.at_eol() || p.is_op(";") {
                    n()
                } else {
                    super::pypexpr::testlist(p)?
                };
                if p.eat_id("from") {
                    super::pypexpr::expr(p)?; // cause jetée (pyast)
                }
                o(&[("t", s("Raise")), ("v", v)])
            }
            "assert" => {
                p.i += 1;
                let t = super::pypexpr::expr(p)?;
                if p.eat_op(",") {
                    super::pypexpr::expr(p)?; // msg jeté (pyast)
                }
                o(&[("t", s("Assert")), ("test", t)])
            }
            "del" => {
                p.i += 1;
                o(&[("t", s("Del")), ("tg", a(super::pypstmt3::targets(p)?))])
            }
            "global" | "nonlocal" => {
                p.i += 1;
                let mut names = vec![s(&p.ident()?)];
                while p.eat_op(",") {
                    names.push(s(&p.ident()?));
                }
                o(&[("t", s(if w == "nonlocal" { "Nonlocal" } else { "Global" })), ("names", a(names))])
            }
            "import" | "from" => {
                let from = w == "from";
                p.i += 1;
                let mut mods: Vec<Json> = Vec::new();
                let dotted = |p: &mut P| -> Result<String, String> {
                    let mut full = p.ident()?;
                    while p.eat_op(".") {
                        if let Ok(x) = p.ident() {
                            full.push('.');
                            full.push_str(&x);
                        }
                    }
                    Ok(full)
                };
                let mut names: Vec<Json> = Vec::new();
                if from {
                    if let Ok(m) = dotted(p) {
                        mods.push(s(&m));
                    }
                    names = super::pypstmt3::from_names(p);
                } else {
                    while !p.at_eol() && !p.is_op(";") {
                        if let Ok(m) = dotted(p) {
                            mods.push(s(&m));
                            if p.eat_id("as") {
                                let _ = p.ident();
                            }
                        } else {
                            p.i += 1;
                        }
                        if !p.eat_op(",") {
                            break;
                        }
                    }
                }
                while !p.at_eol() && !p.is_op(";") {
                    p.i += 1;
                }
                o(&[
                    ("t", s("Import")),
                    ("mods", a(mods)),
                    ("from", Json::Bool(from)),
                    ("names", a(names)),
                ])
            }
            "pass" | "break" | "continue" => {
                p.i += 1;
                o(&[("t", s(w.as_str()))])
            }
            _ => return super::pypstmt3::expr_stmt(p),
        };
        return Ok(j);
    }
    super::pypstmt3::expr_stmt(p)
}
