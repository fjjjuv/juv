//! Object literal with methods → `class _O_<nm>` + `o = _O_<nm>()`:
//! `{x: v, m(a){B}, get g(){B}, set s(v){B}, f: function(…){B}}` —
//! methods with `self` (`this` works), `get_`/`set_` intercepted
//! by `jget`/`jset`. Shorthand fields `{x}` → `self.x = v` in
//! `init`. Sans méthode → `None` (Dict ordinaire). `...o`+méthode
//! → refus. Aussi `iife` : `let x = (function(…){B})(a)` →
//! `def _I_<nm>(…){B}` + call, and a bare IIFE as a statement.

use super::jse::expr;
use super::jsj::{assign, call, js, name, obj, P};
use super::jsl::T;
use juv_eval::json_parse::Json;

pub(super) fn fnm(nm: &str, args: Vec<String>, defs: Vec<Json>,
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

/// `x = {…}` as a statement (`jsp`): method object → `objcls`.
pub fn assign_obj(p: &mut P) -> Result<Option<Vec<Json>>, String> {
    let T::Id(nm) = p.peek().clone() else { return Ok(None) };
    if !(matches!(p.at(1), T::Op("=")) && matches!(p.at(2), T::P(b'{'))) {
        return Ok(None);
    }
    let mut q = p.clone();
    q.i += 2;
    let Some(v) = objcls(&mut q, &nm)? else { return Ok(None) };
    *p = q;
    Ok(Some(v))
}

/// `{ … }` body of an object literal — `Some(stmts)` if at least
/// one method/function-value (class emitted), `None` else.
/// `p` must point at `{`.
pub fn objcls(p: &mut P, nm: &str) -> Result<Option<Vec<Json>>, String> {
    p.open(b'{')?;
    let (mut init, mut meths, mut seen) = (vec![], vec![], false);
    let mut pre = vec![]; // classes of nested objects
    while !p.at_p(b'}') {
        if p.at_op("...") {
            if seen {
                return Err(juv_rt::terr!("spread `...` + method in object v0", "spread `...` + méthode dans objet v0"));
            }
            return Ok(None); // Dict handles the spread
        }
        let mut pfx = "";
        if (p.kw("get") || p.kw("set"))
            && matches!(p.at(1), T::Id(_)) && matches!(p.at(2), T::P(b'('))
        {
            pfx = if p.kw("get") { "get_" } else { "set_" };
            p.i += 1;
        }
        let k = match p.bump() {
            T::Id(k) => k,
            T::Str(k) => k,
_ => return Ok(None), // num/computed key → Dict
        };
        p.nl();
        if p.at_p(b'(') { // `m(a){…}` ou `get g(){…}` → méthode
            let (mut args, defs, star) = super::jsp2::params(p)?;
            p.nl();
            let body = super::jsp::suite(p)?;
            args.insert(0, "self".into());
            meths.push(fnm(&format!("{pfx}{k}"), args, defs, star, body));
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
            } else { // `k: v` field → `self.k = v` in init
                // `{a: {n(){}}}` → `pre` subclass (`_O_<nm>_a`).
                let v = if p.at_p(b'{') {
                    let mut q = p.clone();
                    let inner = format!("{nm}_{k}");
                    match objcls(&mut q, &inner)? {
                        Some(cls) => {
                            *p = q;
                            pre.extend(cls.iter().take(cls.len() - 1).cloned());
                            seen = true;
                            call(name(&format!("_O_{inner}")), vec![])
                        }
                        None => expr(p)?,
                    }
                } else { expr(p)? };
                init.push(assign(selfattr(&k), v));
            }
        } else { // shorthand `{x}` → `self.x = x`
            init.push(assign(selfattr(&k), name(&k)));
        }
        p.nl();
        if !p.at_op(",") { break; }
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
    pre.push(obj("Class", &[("name", js(&cn)), ("bases", Json::Arr(vec![])),
        ("body", Json::Arr(body)), ("decs", Json::Arr(vec![]))]));
    pre.push(assign(name(nm), call(name(&cn), vec![])));
    Ok(Some(pre))
}


/// IIFE — moved to `jsobj2.rs` (≤150 lines); re-exported for
/// unchanged `jsobj::iife`/`iife_stmt` callers.
pub use super::jsobj2::{iife, iife_stmt};
