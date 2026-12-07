//! Fonctions et classes JS (`jsp`) : `function f(a, b=1, ...r) {}`
//! → `Fn` (défauts non-terminaux refusés), `let f = (a)=>{…}` → `Fn`
//! via `fn_named` ; `class C [extends B] { ctor(){} m(){} }` → `Class`
//! (`init`/`self` injectés, `static`/get/set refusés v0).

use super::{jse::expr, jsj::{js, name, obj, P}, jsp::suite, jsl::T};
use juv_eval::json_parse::Json;

/// `function f(a, b=1, ...r) { … }` — `name` via `fn_named`.
pub fn func(p: &mut P, name_: Option<String>) -> Result<Json, String> {
    p.i += 1; // `function`
    if p.at_op("*") {
        p.i += 1; // `function*` → `def` (le `yield` fait le générateur)
    }
    let nm = match name_ {
        Some(n) => n,
        None => match p.bump() {
            T::Id(n) => n,
            t => return Err(format!("nom de fonction attendu, vu {t:?}")),
        },
    };
    let (args, defs, star) = params(p)?;
    p.nl();
    Ok(fn_obj(&nm, args, defs, star, suite(p)?))
}

/// `let f = (a)=>{…}` — même Fn, nom connu d'avance.
pub fn fn_named(nm: &str, args: Vec<String>, defs: Vec<Json>,
    star: Option<String>, p: &mut P) -> Result<Json, String> {
    Ok(fn_obj(nm, args, defs, star, suite(p)?))
}

/// `{"t":"Fn",…}` — `star`/`kw` nuls si absents ; `arguments`
/// → `*arguments` + prologue (`jsarg`).
fn fn_obj(nm: &str, args: Vec<String>, defs: Vec<Json>,
    star: Option<String>, body: Vec<Json>) -> Json {
    let (args, defs, star, body) =
        super::jsarg::apply(args, defs, star, body);
    obj(
        "Fn",
        &[("name", js(nm)),
          ("args", Json::Arr(args.iter().map(|a| js(a)).collect())),
          ("defs", Json::Arr(defs)),
          ("star", star.map(|s| js(&s)).unwrap_or(Json::Null)),
          ("kw", Json::Null),
          ("body", Json::Arr(body)),
          ("decs", Json::Arr(vec![]))],
    )
}

/// `(a, b=1, ...r)` → (args, defs, star) ; défaut suivi d'un paramètre
/// nu → refus (l'AST-Python aligne `defs` à la fin).
pub fn params(p: &mut P) -> Result<(Vec<String>, Vec<Json>, Option<String>), String> {
    p.open(b'(')?;
    let (mut args, mut defs, mut star) = (vec![], vec![], None);
    while !p.at_p(b')') {
        if p.at_op("...") {
            p.i += 1;
            let T::Id(n) = p.bump() else { return Err("rest : ident attendu".into()) };
            star = Some(n);
            p.nl();
            break; // `...r` est terminal
        }
        let T::Id(n) = p.bump() else { return Err("paramètre attendu".into()) };
        args.push(n);
        p.nl();
        if p.at_op("=") {
            p.i += 1;
            p.nl();
            defs.push(expr(p)?);
            p.nl();
        } else if !defs.is_empty() {
            return Err("paramètre sans défaut après un défaut".into());
        }
        if !p.at_op(",") {
            break;
        }
        p.i += 1;
        p.nl();
    }
    p.close(b')')?;
    Ok((args, defs, star))
}

/// `class C [extends B] { members }` — `constructor` → `init`,
/// `self` injecté en 1er paramètre, `this` → `self` (primaire).
pub fn class(p: &mut P) -> Result<Json, String> {
    p.i += 1; // `class`
    let T::Id(nm) = p.bump() else { return Err("nom de classe attendu".into()) };
    class_body(p, &nm)
}

/// Corps de classe après le nom — `let C = class [N] {…}`.
pub fn class_body(p: &mut P, nm: &str) -> Result<Json, String> {
    let mut bases = vec![];
    p.nl(); // `extends`/membres
    if p.kw("extends") {
        p.i += 1;
        p.nl();
        bases.push(expr(p)?);
        p.nl();
    }
    p.p(b'{')?;
    let mut body = vec![];
    loop {
        p.nl();
        if p.at_p(b'}') {
            p.i += 1;
            break;
        }
        if matches!(p.peek(), T::Eof) {
            return Err("'}' manquant".into());
        }
        // `get x()`/`set x(v)`/`static m()` — `get()` seul est une
        // méthode ordinaire nommée 'get'.
        if p.kw("static")
            || ((p.kw("get") || p.kw("set")) && matches!(p.at(1), T::Id(_)))
        {
            return Err("static/get/set de classe non supportés v0".into());
        }
        let T::Id(m) = p.bump() else {
            return Err(format!("membre attendu, vu {:?}", p.peek()))
        };
        let is_ctor = m == "constructor";
        // Champ `x = e;` → attribut de classe.
        if p.at_op("=") {
            p.i += 1;
            p.nl();
            body.push(super::jsj::assign(name(&m), expr(p)?));
            continue;
        }
        if !p.at_p(b'(') {
            return Err(format!("méthode ou champ attendu, vu {:?}", p.peek()));
        }
        let (mut args, defs, star) = params(p)?;
        args.insert(0, "self".into());
        p.nl();
        let inner = suite(p)?;
        body.push(fn_obj(if is_ctor { "init" } else { &m }, args, defs, star, inner));
    }
    Ok(obj(
        "Class",
        &[("name", js(&nm)), ("bases", Json::Arr(bases)),
          ("body", Json::Arr(body)), ("decs", Json::Arr(vec![]))],
    ))
}
