//! Contrôle JS (`jsp`) : `if/else if/else` → `If` (ore chaînée),
//! `while`, `do…while` → `while true` + garde inversée, `for` —
//! `of`/`in` → `For` ; C-style → `jspf` (range canonique ou
//! dé-sucrage `init; while(test){…;step}`).

use super::jse::expr;
use super::jsj::{js, name, obj, P};
use super::jsj2::semi;
use super::jsp::suite;
use super::jsl::T;
use juv_eval::json_parse::Json;

/// `if (e) s [else …]` — `else if` → `ore=[If]` (l'émetteur
/// produit `elif`/`else` sur la chaîne).
pub fn if_(p: &mut P) -> Result<Json, String> {
    p.i += 1;
    p.open(b'(')?;
    let test = expr(p)?;
    p.close(b')')?;
    let body = suite(p)?;
    // `if (x) y(); else z()` — un `;` peut précéder `else`,
    // mais il ne se consomme qu'en lookahead (sinon `boundary`
    // perd le terminateur du statement).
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
    // `do y(); while (x)` — `;` avant `while` : lookahead.
    let mut q = p.clone();
    semi(&mut q);
    if !q.kw("while") { return Err("'while' attendu après 'do'".into()); }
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

/// `for (` : `of`/`in` → `For` ; sinon C-style (`jspf`).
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
            let it = expr(p)?;
            p.close(b')')?;
            return Ok(vec![obj(
                "For",
                &[("tg", name(&n)), ("it", it),
                  ("body", Json::Arr(suite(p)?)), ("ore", Json::Arr(vec![]))],
            )]);
        }
    }
    // `for ({a, b: c} of os)` — chaque élément déstructuré :
    // `for _e in os: a = _e["a"]; c = _e["b"]; …`.
    if p.at_p(b'{') {
        let pairs = super::jspd::pattern_obj(p)?;
        p.nl();
        if !p.kw("of") {
            return Err("for destructuré : 'of' attendu".into());
        }
        p.i += 1;
        let it = expr(p)?;
        p.close(b')')?;
        let mut body: Vec<Json> = pairs
            .into_iter()
            .map(|(nm, key)| {
                super::jsj::assign(
                    name(&nm),
                    obj("Sub", &[("v", name("_e")), ("s", key)]),
                )
            })
            .collect();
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
            return Err("for destructuré : 'of' attendu".into());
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
