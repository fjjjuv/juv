//! Littéral objet avec méthodes → `class _O_<nm>` + `o = _O_<nm>()`:
//! `{x: v, m(a){B}, get g(){B}, set s(v){B}, f: function(…){B}}` —
//! méthodes avec `self` (`this` marche), `get_`/`set_` interceptés
//! par `jget`/`jset`. Champs/shorthand `{x}` → `self.x = v` dans
//! `init`. Sans méthode → `None` (Dict ordinaire). `...o`+méthode
//! → refus. Aussi `iife` : `let x = (function(…){B})(a)` →
//! `def _I_<nm>(…){B}` + appel, et IIFE nue en statement.

use super::jse::expr;
use super::jsj::{assign, call, js, name, obj, P};
use super::jsl::T;
use juv_eval::json_parse::Json;

fn fnm(nm: &str, args: Vec<String>, defs: Vec<Json>,
    star: Option<String>, body: Vec<Json>) -> Json {
    obj("Fn", &[("name", js(nm)),
        ("args", Json::Arr(args.iter().map(|a| js(a)).collect())),
        ("defs", Json::Arr(defs)),
        ("star", star.map(|s| js(&s)).unwrap_or(Json::Null)),
        ("kw", Json::Null), ("body", Json::Arr(body)),
        ("decs", Json::Arr(vec![]))])
}

fn selfattr(k: &str) -> Json { // `self.k`
    obj("Attr", &[("v", name("self")), ("a", js(k))])
}

/// Corps `{ … }` d'un littéral objet — `Some(stmts)` si au moins
/// une méthode/valeur-fonction (classe émise), `None` sinon.
/// `p` doit pointer sur `{`.
pub fn objcls(p: &mut P, nm: &str) -> Result<Option<Vec<Json>>, String> {
    p.open(b'{')?;
    let (mut init, mut meths, mut seen) = (vec![], vec![], false);
    while !p.at_p(b'}') {
        if p.at_op("...") {
            if seen {
                return Err("spread `...` + méthode dans objet v0".into());
            }
            return Ok(None); // Dict gère le spread
        }
        let mut pre = "";
        if (p.kw("get") || p.kw("set"))
            && matches!(p.at(1), T::Id(_)) && matches!(p.at(2), T::P(b'('))
        {
            pre = if p.kw("get") { "get_" } else { "set_" };
            p.i += 1;
        }
        let k = match p.bump() {
            T::Id(k) => k,
            T::Str(k) => k,
            _ => return Ok(None), // clé num/computée → Dict
        };
        p.nl();
        if p.at_p(b'(') { // `m(a){…}` ou `get g(){…}` → méthode
            let (mut args, defs, star) = super::jsp2::params(p)?;
            p.nl();
            let body = super::jsp::suite(p)?;
            args.insert(0, "self".into());
            meths.push(fnm(&format!("{pre}{k}"), args, defs, star, body));
            seen = true;
        } else if p.at_op(":") {
            p.i += 1;
            p.nl();
            if p.kw("function") { // `f: function(…){…}` → méthode
                p.i += 1;
                if p.at_op("*") { p.i += 1; }
                if matches!(p.peek(), T::Id(_)) { p.i += 1; }
                let (mut args, defs, star) = super::jsp2::params(p)?;
                p.nl();
                let body = super::jsp::suite(p)?;
                args.insert(0, "self".into());
                meths.push(fnm(&k, args, defs, star, body));
                seen = true;
            } else { // champ `k: v` → `self.k = v` dans init
                init.push(assign(selfattr(&k), expr(p)?));
            }
        } else { // shorthand `{x}` → `self.x = x`
            init.push(assign(selfattr(&k), name(&k)));
        }
        p.nl();
        if !p.at_op(",") {
            break;
        }
        p.i += 1;
        p.nl();
    }
    p.close(b'}')?;
    if !seen {
        return Ok(None);
    }
    let cn = format!("_O_{nm}");
    let mut body = vec![fnm("init", vec!["self".into()], vec![], None, init)];
    body.extend(meths);
    Ok(Some(vec![
        obj("Class", &[("name", js(&cn)), ("bases", Json::Arr(vec![])),
            ("body", Json::Arr(body)), ("decs", Json::Arr(vec![]))]),
        assign(name(nm), call(name(&cn), vec![])),
    ]))
}

/// `(function(…){B})(args)` IIFE → `def _I_<nm>` + `nm = _I_<nm>(a)`
/// — `p` sur `(` devant `function` ; `None` si forme non reconnue.
pub fn iife(p: &mut P, nm: &str) -> Result<Option<Vec<Json>>, String> {
    p.open(b'(')?;
    if !p.kw("function") {
        return Ok(None);
    }
    p.i += 1;
    if p.at_op("*") { p.i += 1; }
    if matches!(p.peek(), T::Id(_)) { p.i += 1; } // nom interne
    let (args, defs, star) = super::jsp2::params(p)?;
    p.nl();
    let body = super::jsp::suite(p)?;
    p.close(b')')?;
    if !p.at_p(b'(') {
        return Err("`(...)` : appel IIFE attendu".into());
    }
    let fn_ = format!("_I_{nm}");
    let mut call_args = vec![];
    p.open(b'(')?;
    while !p.at_p(b')') {
        p.nl();
        call_args.push(expr(p)?);
        p.nl();
        if !p.at_op(",") {
            break;
        }
        p.i += 1;
    }
    p.close(b')')?;
    Ok(Some(vec![
        fnm(&fn_, args, defs, star, body),
        assign(name(nm), call(name(&fn_), call_args)),
    ]))
}

/// `(function(){B})(a)` nu en statement → `def _iifeN` + `ExprStmt`
/// (appel seul). Essai sur clone, commit si reconnu.
pub fn iife_stmt(p: &mut P) -> Result<Option<Vec<Json>>, String> {
    if !(p.at_p(b'(') && matches!(p.at(1), T::Id(f) if f == "function")) {
        return Ok(None);
    }
    let mut q = p.clone();
    let nm = format!("_iife{}", p.oc);
    let Some(v) = iife(&mut q, &nm)? else { return Ok(None) };
    let c = super::pyexpr::get(&v[1], "v").cloned().unwrap_or(Json::Null);
    *p = q;
    p.oc += 1;
    Ok(Some(vec![v[0].clone(), obj("ExprStmt", &[("v", c)])]))
}
