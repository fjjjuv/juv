//! JS control (`jsp`): `if/else if/else` → `If` (chained ore),
//! `while`, `do…while` → `while true` + inverted guard, `for` —
//! `of`/`in` → `For` ; C-style → `jspf` (range canonique ou
//! dé-sucrage `init; while(test){…;step}`).

use super::jse::expr;
use super::jsj::{js, name, obj, P};
use super::jsj2::semi;
use super::jsp::suite;
use super::jsl::T;
use juv_eval::json_parse::Json;

/// `if (e) s [else …]` — `else if` → `ore=[If]` (l'émetteur
/// produces `elif`/`else` on the chain).
pub fn if_(p: &mut P) -> Result<Json, String> {
    p.i += 1;
    p.open(b'(')?;
    let test = expr(p)?;
    p.close(b')')?;
    let body = suite(p)?;
    // `if (x) y(); else z()` — a `;` may precede `else`,
    // but it's only consumed in lookahead (else `boundary`
    // loses the statement terminator).
    let mut q = p.clone();
    semi(&mut q);
    let ore = if q.kw("else") {
        *p = q;
        p.i += 1;
        p.nl();
        if p.kw("if") { vec![if_(p)?] } else { suite(p)? }
    } else {
        vec![]
    };
    Ok(obj(
        "If",
        &[("test", test), ("body", Json::Arr(body)), ("ore", Json::Arr(ore))],
    ))
}

pub fn while_(p: &mut P) -> Result<Json, String> {
    p.i += 1;
    p.open(b'(')?;
    let test = expr(p)?;
    p.close(b')')?;
    let body = suite(p)?;
    Ok(obj(
        "While",
        &[("test", test), ("body", Json::Arr(body)), ("ore", Json::Arr(vec![]))],
    ))
}

/// `do s while (e)` → `while true: s; if !(e): break`.
pub fn dowhile(p: &mut P) -> Result<Json, String> {
    p.i += 1;
    let mut body = suite(p)?;
    // `do y(); while (x)` — `;` before `while`: lookahead.
    let mut q = p.clone();
    semi(&mut q);
    if !q.kw("while") { return Err(juv_rt::terr!("'while' expected after 'do'", "'while' attendu après 'do'")); }
    *p = q;
    p.i += 1;
    p.open(b'(')?;
    let test = expr(p)?;
    p.close(b')')?;
    let guard = obj(
        "If",
        &[("test", obj("UnOp", &[("op", js("Not")), ("v", test)])),
          ("body", Json::Arr(vec![obj("Break", &[])])),
          ("ore", Json::Arr(vec![]))],
    );
    body.push(guard);
    Ok(obj(
        "While",
        &[("test", obj("Const", &[("v", Json::Bool(true))])),
          ("body", Json::Arr(body)), ("ore", Json::Arr(vec![]))],
    ))
}

/// `for (`: `of`/`in` → `For`; else C-style (`jspf`).
pub fn for_(p: &mut P) -> Result<Vec<Json>, String> {
    p.i += 1;
    p.open(b'(')?;
    let decl_k = p.kw("let") || p.kw("const") || p.kw("var");
    if decl_k {
        p.i += 1;
        p.nl();
    }
    if let T::Id(n) = p.peek().clone() {
        let kw = match p.at(1) {
            T::Id(x) if x == "of" => true,
            T::Id(x) if x == "in" => true,
            _ => false,
        };
        if kw {
            p.i += 2;
            // `for…of` on a `{_it,_i}` iterator → `jvalues` extracts.
            let it = super::jsj::call(
                super::jsj::name("jvalues"), vec![expr(p)?]);
            p.close(b')')?;
            return Ok(vec![obj(
                "For",
                &[("tg", name(&n)), ("it", it),
                  ("body", Json::Arr(suite(p)?)), ("ore", Json::Arr(vec![]))],
            )]);
        }
    }
    // `for ({a, b: c, d = 1} of os)` — each element
    // destructured (`expand_obj` handles defaults and nesting).
    if p.at_p(b'{') {
        let bs = super::jspd2::pattern_obj(p)?;
        p.nl();
        if !p.kw("of") {
            return Err(juv_rt::terr!("destructuring for: 'of' expected", "for destructuré : 'of' attendu"));
        }
        p.i += 1;
        let it = expr(p)?;
        p.close(b')')?;
        let mut body = super::jspd2::expand_obj(name("_e"), &bs);
        body.extend(suite(p)?);
        return Ok(vec![obj(
            "For",
            &[("tg", name("_e")), ("it", it),
              ("body", Json::Arr(body)), ("ore", Json::Arr(vec![]))],
        )]);
    }
    // `for ([a, b] of pairs)` — cible destructurée.
    if p.at_p(b'[') {
        let tg = super::jspd::pattern_list(p)?;
        p.nl();
        if !p.kw("of") {
            return Err(juv_rt::terr!("destructuring for: 'of' expected", "for destructuré : 'of' attendu"));
        }
        p.i += 1;
        let it = expr(p)?;
        p.close(b')')?;
        return Ok(vec![obj(
            "For",
            &[("tg", tg), ("it", it),
              ("body", Json::Arr(suite(p)?)), ("ore", Json::Arr(vec![]))],
        )]);
    }
    super::jspf::cfor(p)
}
