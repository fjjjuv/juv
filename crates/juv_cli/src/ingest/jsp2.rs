//! Fonctions et classes JS (`jsp`) : `function f(a, b=1, ...r) {}`
//! → `Fn` (défauts non-terminaux refusés), `let f = (a)=>{…}` → `Fn`
//! via `fn_named` ; `class C [extends B] { ctor(){} m(){} }` → `Class`
//! (`init`/`self` injected, `static`/`get`/`set` → `get_x`/`set_x`/no self).

use super::{jse::expr, jsj::{js, name, obj, P}, jsp::suite, jsl::T};
use juv_eval::json_parse::Json;

/// `function f(a, b=1, ...r) { … }` — `name` via `fn_named`.
pub fn func(p: &mut P, name_: Option<String>) -> Result<Json, String> {
    p.i += 1; // `function`
    let gen = p.at_op("*"); // `function*` → `def` (yield = générateur)
    if gen { p.i += 1; }
    let nm = match name_ {
        Some(n) => n,
        None => match p.bump() {
            T::Id(n) => n,
            t => return Err(juv_rt::terr!("function name expected, got {t:?}", "nom de fonction attendu, vu {t:?}")),
        },
    };
    if gen { p.gens.push(nm.clone()); } // `g()` → `jgen` (jse2)
    let (args, defs, star) = params(p)?;
    p.nl();
    Ok(fn_obj(&nm, args, defs, star, suite(p)?, vec![]))
}

/// `let f = (a)=>{…}` — same Fn, name known in advance.
pub fn fn_named(nm: &str, args: Vec<String>, defs: Vec<Json>,
    star: Option<String>, p: &mut P) -> Result<Json, String> {
    Ok(fn_obj(nm, args, defs, star, suite(p)?, vec![]))
}

/// `{"t":"Fn",…}` — `star`/`kw` nuls si absents ; `arguments`
/// → `*arguments` + prologue (`jsarg`).
fn fn_obj(nm: &str, args: Vec<String>, defs: Vec<Json>,
    star: Option<String>, body: Vec<Json>, decs: Vec<Json>) -> Json {
    let (args, defs, star, body) =
        super::jsarg::apply(args, defs, star, body);
    obj("Fn", &[("name", js(nm)),
        ("args", Json::Arr(args.iter().map(|a| js(a)).collect())),
        ("defs", Json::Arr(defs)),
        ("star", star.map(|s| js(&s)).unwrap_or(Json::Null)),
        ("kw", Json::Null), ("body", Json::Arr(body)),
        ("decs", Json::Arr(decs))])
}

/// `(a, b=1, ...r)` → (args, defs, star); a default followed by a bare
/// param → refused (Python AST aligns `defs` at the end).
pub fn params(p: &mut P) -> Result<(Vec<String>, Vec<Json>, Option<String>), String> {
    p.open(b'(')?;
    let (mut args, mut defs, mut star) = (vec![], vec![], None);
    while !p.at_p(b')') {
        if p.at_op("...") {
            p.i += 1;
            let T::Id(n) = p.bump() else { return Err(juv_rt::terr!("rest : ident expected", "rest : ident attendu")) };
            star = Some(n);
            p.nl();
            break; // `...r` is terminal
        }
        let T::Id(n) = p.bump() else { return Err(juv_rt::terr!("parameter expected", "paramètre attendu")) };
        args.push(n);
        p.nl();
        if p.at_op("=") {
            p.i += 1;
            p.nl();
            defs.push(expr(p)?);
            p.nl();
        } else if !defs.is_empty() {
            return Err(juv_rt::terr!("parameter without default after a default", "paramètre sans défaut après un défaut"));
        }
        if !p.at_op(",") { break; }
        p.i += 1;
        p.nl();
    }
    p.close(b')')?;
    Ok((args, defs, star))
}

/// `class C [extends B] {…}` → stmts (ctor → `init`, self injecté).
pub fn class(p: &mut P) -> Result<Vec<Json>, String> {
    p.i += 1; // `class`
    let T::Id(nm) = p.bump() else { return Err(juv_rt::terr!("class name expected", "nom de classe attendu")) };
    let mut post = vec![];
    let c = class_body(p, &nm, &mut post)?;
    post.insert(0, c);
    Ok(post)
}

/// Class body — `post` receives `static {}`s (executed
/// after the class — `C.x` is visible there).
pub fn class_body(p: &mut P, nm: &str,
    post: &mut Vec<Json>) -> Result<Json, String> {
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
        if matches!(p.peek(), T::Eof) { return Err(juv_rt::terr!("'}}' missing", "'}}' manquant")) }
        // `static m()` → method without `self`; `get x()`/`set x(v)`
        // → `get_x`/`set_x` (called by `jget`/`jset`); `get()`
        // seul = méthode ordinaire nommée 'get'.
        let statik = p.kw("static");
        let mut pre = "";
        if statik {
            p.i += 1;
            // `static {…}` → stmts executed after `class C`.
            if p.at_p(b'{') { post.extend(suite(p)?); continue }
        } else if (p.kw("get") || p.kw("set")) && matches!(p.at(1), T::Id(_)) {
            pre = if p.kw("get") { "get_" } else { "set_" };
            p.i += 1;
        }
        let T::Id(m) = p.bump()
            else { return Err(juv_rt::terr!("member expected, got {:?}", "membre attendu, vu {:?}", p.peek())) };
        let is_ctor = m == "constructor" && !statik && pre.is_empty();
        let m = format!("{pre}{m}");
        if p.at_op("=") { // champ `x = e;` → attribut de classe
            p.i += 1;
            p.nl();
            body.push(super::jsj::assign(name(&m), expr(p)?));
            super::jsj2::semi(p); // `;`/Nl after the value
            continue;
        }
        if !p.at_p(b'(') {
            return Err(juv_rt::terr!("member expected, got {:?}", "membre attendu, vu {:?}", p.peek()));
        }
        let (mut args, defs, star) = params(p)?;
        if !statik { args.insert(0, "self".into()) }
        p.nl();
        let nm2 = if is_ctor { "init" } else { &m };
        // `static m()` → `@staticmethod` → `obj.m(5)` sans self.
        body.push(fn_obj(nm2, args, defs, star, suite(p)?,
            if statik { vec![name("staticmethod")] } else { vec![] }));
    }
    Ok(obj(
        "Class",
        &[("name", js(&nm)), ("bases", Json::Arr(bases)),
          ("body", Json::Arr(body)), ("decs", Json::Arr(vec![]))],
    ))
}
