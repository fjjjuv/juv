//! `try`/`except`/`else`/`finally` + `match`/`case` (soft kw,
//! rewind on failure — `match = 5` stays an expression).

use super::pyp::{a, n, o, s, P};
use juv_eval::json_parse::Json;

pub fn try_stmt(p: &mut P) -> Result<Json, String> {
    p.i += 1; // try
    let body = p.block()?;
    let mut hs = Vec::new();
    while p.is_id("except") {
        p.i += 1;
        if p.eat_op("*") {
            return p.err(&juv_rt::terr!("except* not supported", "except* non supporté"));
        }
        let ty = if p.is_op(":") {
            n()
        } else {
            super::pypexpr::expr(p)?
        };
        let name = if p.eat_id("as") {
            s(&p.ident()?)
        } else {
            n()
        };
        let hbody = p.block()?;
        hs.push(a(vec![ty, name, a(hbody)]));
    }
    if hs.is_empty() && !p.is_id("finally") {
        return p.err(&juv_rt::terr!("`except`/`finally` expected", "`except`/`finally` attendu"));
    }
    let ore = if p.eat_id("else") { p.block()? } else { vec![] };
    let fin = if p.eat_id("finally") { p.block()? } else { vec![] };
    Ok(o(&[
        ("t", s("Try")),
        ("body", a(body)),
        ("hs", a(hs)),
        ("ore", a(ore)),
        ("fin", a(fin)),
    ]))
}

/// `match subj:` Ind (case pat [if g]: block)+ Ded — soft kw :
/// l'appelant rewind et reparse en expression si Err.
pub fn match_stmt(p: &mut P) -> Result<Json, String> {
    p.i += 1; // match
    let subj = super::pypexpr::testlist(p)?;
    p.need_op(":")?;
    p.nls();
    if p.at() != &super::pytok::T::Ind {
        return p.err(&juv_rt::terr!("`match` block expected", "bloc `match` attendu"));
    }
    p.i += 1;
    let mut cs = Vec::new();
    loop {
        p.nls();
        if !p.is_id("case") {
            break;
        }
        let save = p.i;
        p.i += 1;
        match one_case(p) {
            Ok(c) => cs.push(c),
            Err(_) => {
                p.i = save;
                break;
            }
        }
    }
    if cs.is_empty() {
        return p.err(&juv_rt::terr!("`case` expected in `match`", "`case` attendu dans `match`"));
    }
    if p.at() == &super::pytok::T::Ded {
        p.i += 1;
    }
    Ok(o(&[
        ("t", s("Match")),
        ("subj", subj),
        ("cs", a(cs)),
    ]))
}

/// `with ctx [as v], ctx2:` — items `(ctx, optvars|null)`.
/// Seul `with open(...) as x:` est traduisible (read_file donne
/// le contenu — pas de protocole) ; tout autre gestionnaire de
/// contexte Python (`__enter__`/`__exit__` ≠ dunders juv) → refus.
pub fn with_stmt(p: &mut P) -> Result<Json, String> {
    p.i += 1;
    let mut items = Vec::new();
    loop {
        let ctx = super::pypexpr::expr(p)?;
        let is_open = super::pyexpr::tag(&ctx) == "Call"
            && super::pyexpr::get(&ctx, "f")
                .map(|f| super::pyexpr::s(f, "id") == "open")
                .unwrap_or(false);
        if !is_open {
            return p.err(&juv_rt::terr!(
                "ingest: `with` context manager not translatable (v0) — only `with open(p) as f:` is supported",
                "ingest : `with` non traduisible (v0) — seul `with open(p) as f:` est supporté"
            ));
        }
        let var = if p.eat_id("as") {
            super::pypexpr::testlist(p)?
        } else {
            n()
        };
        items.push(a(vec![ctx, var]));
        if !p.eat_op(",") {
            break;
        }
    }
    let body = p.block()?;
    Ok(o(&[
        ("t", s("With")),
        ("items", a(items)),
        ("body", a(body)),
    ]))
}

/// `case pat [if g]: block` → `[pat, guard|null, [stmts]]`.
fn one_case(p: &mut P) -> Result<Json, String> {
    let pat = super::pypat::pat(p)?;
    let guard = if p.eat_id("if") {
        super::pypexpr::expr(p)?
    } else {
        n()
    };
    let body = p.block()?;
    Ok(a(vec![pat, guard, a(body)]))
}
