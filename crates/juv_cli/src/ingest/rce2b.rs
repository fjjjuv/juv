//! Macros `nom!(args)` du front Rust :
//! `println!`/`print!`/`eprintln!`/`eprint!`→`rprintln`/`rprint`/
//! `reprintln`/`reprint` ; `format!`/`format_args!`→`rformat` ;
//! `vec![…]`→List / `vec![x;n]`→`[x]*n` ; `assert!`/`assert_eq!`/
//! `assert_ne!`→`rassert` ; `panic!`/`unreachable!`/`todo!`/
//! `unimplemented!`→`rpanic` ; `dbg!`→`rdbg`.

use super::jsj::{bin, call, cmp, name, obj};
use super::jsl::T;
use super::rc::P;
use juv_eval::json_parse::Json;

/// `nom ! (a, b)` — `!` already seen. `(`/`[`/`{` delimiters.
pub(super) fn mac(p: &mut P, n: &str) -> Result<Json, String> {
    p.i += 1; // `!`
    let open = match p.peek().clone() {
        T::P(c @ (b'(' | b'[' | b'{')) => c,
        t => return Err(juv_rt::terr!("macro `{n}!`: delimiter expected, got {t:?}", "macro `{n}!` : délimiteur attendu, vu {t:?}")),
    };
    if n == "vec" {
        return vec_mac(p);
    }
    p.i += 1;
    let close = match open {
        b'(' => b')',
        b'[' => b']',
        _ => b'}',
    };
    let mut a = vec![];
    while !p.at_p(close) {
        a.push(super::rce::expr(p)?);
        p.nl();
        if p.at_op(",") {
            p.i += 1;
            p.nl();
        } else {
            break;
        }
    }
    p.p(close)?;
    // `{:` spec debug/pretty (`?`, `#`, `*`) — le formateur juv
    // les rejetait APRÈS émission (N37) → refus ici.
    if let Some(bad) = dbg_spec(&a) {
        return Err(juv_rt::terr!(
            "Rust debug/pretty spec `{bad}` unsupported (v0)",
            "spec Rust debug/pretty `{bad}` non supportée (v0)"));
    }
    let c = |f: &str| call(name(f), a.clone());
    Ok(match n {
        "println" => c("rprintln"),
        "print" => c("rprint"),
        "eprintln" => c("reprintln"),
        "eprint" => c("reprint"),
        "format" | "format_args" => c("rformat"),
        "assert" => c("rassert"),
        "assert_eq" => {
            let Some(x) = a.first().cloned() else {
                return Err(juv_rt::terr!("`assert_eq!` expects 2 args", "`assert_eq!` attend 2 args"));
            };
            let y = a.get(1).cloned().unwrap_or(Json::Null);
            return Ok(call(name("rassert"), vec![cmp(x, "Eq", y)]));
        }
        "assert_ne" => {
            let Some(x) = a.first().cloned() else {
                return Err(juv_rt::terr!("`assert_ne!` expects 2 args", "`assert_ne!` attend 2 args"));
            };
            let y = a.get(1).cloned().unwrap_or(Json::Null);
            return Ok(call(name("rassert"), vec![cmp(x, "NotEq", y)]));
        }
        "panic" | "unreachable" | "todo" | "unimplemented" =>
            c("rpanic"),
        "dbg" => c("rdbg"),
        "write" | "writeln" | "format_args_nl" =>
            return Err(juv_rt::terr!("macro `{n}!` not supported (v0)", "macro `{n}!` non supportée (v0)")),
        _ => return Err(format!("macro `{n}!` inconnue (v0)")),
    })
}

/// `a[0]` gabarit `Const Str` → spec `{:…}` debug/pretty trouvée.
fn dbg_spec(a: &[Json]) -> Option<String> {
    let Json::Obj(o) = a.first()? else { return None };
    if !matches!(o.get("t"), Some(Json::Str(t)) if t == "Const") {
        return None;
    }
    let Json::Str(t) = o.get("v")? else { return None };
    let mut it = t.chars().peekable();
    while let Some(c) = it.next() {
        if c == '{' && it.peek() == Some(&':') {
            it.next();
            let spec: String = it.by_ref().take_while(|x| *x != '}').collect();
            if spec.contains('?') || spec.contains('#') || spec.contains('*') {
                return Some(format!("{{:{spec}}}"));
            }
        }
    }
    None
}

/// `vec![e, …]` → List ; `vec![x; n]` → `[x] * n`.
fn vec_mac(p: &mut P) -> Result<Json, String> {
    if !p.at_p(b'[') {
        return Err(juv_rt::terr!("`vec!` expects `[…]`", "`vec!` attend `[…]`"));
    }
    p.i += 1;
    p.nl();
    if p.at_p(b']') {
        p.i += 1;
        return Ok(obj("List", &[("elts", Json::Arr(vec![]))]));
    }
    let e = super::rce::expr(p)?;
    p.nl();
    if p.at_op(";") {
        p.i += 1;
        let n = super::rce::expr(p)?;
        p.p(b']')?;
        let one = obj("List", &[("elts", Json::Arr(vec![e]))]);
        return Ok(bin(one, "Mult", n));
    }
    let mut elts = vec![e];
    while p.at_op(",") {
        p.i += 1;
        p.nl();
        if p.at_p(b']') {
            break;
        }
        elts.push(super::rce::expr(p)?);
        p.nl();
    }
    p.p(b']')?;
    Ok(obj("List", &[("elts", Json::Arr(elts))]))
}
