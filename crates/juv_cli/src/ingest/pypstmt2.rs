//! Instructions composées (X1) : `@dec`, `def`/`class`/`if`/
//! `while`/`for`/`with` — `try`/`match` : `pypstmt4.rs`. Le `:`
//! opens `block()`; `elif` → `If` nested in `ore` (pyast).

use super::pyp::{a, o, s, P};
use juv_eval::json_parse::Json;

/// `@e` repeated lines before `def`/`class` → attached `decs`.
pub fn deco(p: &mut P, mut decs: Vec<Json>) -> Result<Json, String> {
    while p.eat_op("@") {
        decs.push(super::pypexpr::expr(p)?);
        p.nls();
    }
    let w = match p.at() {
        super::pytok::T::Id(w) => w.clone(),
        _ => return p.err(&juv_rt::terr!("`def`/`class` expected after `@`", "`def`/`class` attendu après `@`")),
    };
    if w == "async" && p.is_id2("def") {
        p.i += 1;
        return compound(p, "def", decs);
    }
    if w != "def" && w != "class" {
        return p.err(&juv_rt::terr!("`def`/`class` expected after `@`", "`def`/`class` attendu après `@`"));
    }
    compound(p, &w, decs)
}

/// Dispatch compound — `kw` ∈ def/class/if/while/for/try/with.
pub fn compound(
    p: &mut P,
    kw: &str,
    decs: Vec<Json>,
) -> Result<Json, String> {
    match kw {
        "def" => def(p, decs),
        "class" => class(p, decs),
        "if" => if_stmt(p),
        "while" => while_stmt(p),
        "for" => for_stmt(p),
        "try" => super::pypstmt4::try_stmt(p),
        "with" => super::pypstmt4::with_stmt(p),
        _ => p.err(&juv_rt::terr!("unknown compound", "compound inconnu")),
    }
}

fn def(p: &mut P, decs: Vec<Json>) -> Result<Json, String> {
    p.i += 1; // def
    let name = p.ident()?;
    let (args, defs, star, kw, _) = super::pypexpr5::params(p, true)?;
    if p.eat_op("->") {
        super::pypexpr::expr(p)?; // return annotation discarded (pyast)
    }
    let body = p.block()?;
    Ok(o(&[
        ("t", s("Fn")),
        ("name", s(&name)),
        ("args", a(args.into_iter().map(|w| s(&w)).collect())),
        ("defs", a(defs)),
        ("star", star),
        ("kw", kw),
        ("body", a(body)),
        ("decs", a(decs)),
    ]))
}

fn class(p: &mut P, decs: Vec<Json>) -> Result<Json, String> {
    p.i += 1; // class
    let name = p.ident()?;
    let mut bases = Vec::new();
    if p.is_op("(") {
        p.i += 1;
        let (pos, _kws) = super::pypexpr4::callargs(p)?;
        p.need_op(")")?;
        bases = pos; // metaclass=… : kwarg jeté (pyast idem)
    }
    let body = p.block()?;
    Ok(o(&[
        ("t", s("Class")),
        ("name", s(&name)),
        ("bases", a(bases)),
        ("body", a(body)),
        ("decs", a(decs)),
    ]))
}

fn if_stmt(p: &mut P) -> Result<Json, String> {
    p.i += 1; // if
    let test = super::pypexpr::expr(p)?;
    let body = p.block()?;
    let mut ore = Vec::new();
    if p.is_id("elif") {
        ore.push(if_stmt(p)?); // elif → If imbriqué
    } else if p.eat_id("else") {
        ore = p.block()?;
    }
    Ok(o(&[
        ("t", s("If")),
        ("test", test),
        ("body", a(body)),
        ("ore", a(ore)),
    ]))
}

fn while_stmt(p: &mut P) -> Result<Json, String> {
    p.i += 1;
    let test = super::pypexpr::expr(p)?;
    let body = p.block()?;
    let ore = if p.eat_id("else") { p.block()? } else { vec![] };
    Ok(o(&[
        ("t", s("While")),
        ("test", test),
        ("body", a(body)),
        ("ore", a(ore)),
    ]))
}

fn for_stmt(p: &mut P) -> Result<Json, String> {
    p.i += 1;
    let tg = super::pypexpr::testlist(p)?;
    if !p.eat_id("in") {
        return p.err(&juv_rt::terr!("`in` expected in `for`", "`in` attendu dans `for`"));
    }
    let it = super::pypexpr::testlist(p)?;
    let body = p.block()?;
    let ore = if p.eat_id("else") { p.block()? } else { vec![] };
    Ok(o(&[
        ("t", s("For")),
        ("tg", tg),
        ("it", it),
        ("body", a(body)),
        ("ore", a(ore)),
    ]))
}


