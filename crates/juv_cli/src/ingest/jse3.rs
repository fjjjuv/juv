//! Bas de l'échelle Pratt JS : bitwise > additif > multiplicatif
//! > `**` (droite-assoc) > unaire > postfixe (`jse2`).

use super::jse2::postfix;
use super::jsj::{bin, call, cmp, jadd2, jn, js, name, obj, P};
use super::jsl::T;
use juv_eval::json_parse::Json;

/// `jget(o,"k")` → `o["k"]` in target position (no call).
pub(super) fn unget(t: Json) -> Json {
    let ok = matches!(super::pyexpr::get(&t, "f"), Some(f)
        if super::pyexpr::tag(f) == "Name"
            && super::pyexpr::s(f, "id") == "jget");
    if super::pyexpr::tag(&t) != "Call" || !ok { return t }
    let a = super::pyexpr::arr(&t, "a");
    let g = |i: usize| a.get(i).cloned().unwrap_or(Json::Null);
    obj("Sub", &[("v", g(0)), ("s", g(1))])
}

/// `delete o.k`/`o[k]` → `(jdel(o,k) is none)` ; `delete x` →
/// `false` (non-strict).
pub(super) fn delete_of(t: Json) -> Result<Json, String> {
    let t = unget(t);
    let g = |f: &str| super::pyexpr::get(&t, f).cloned().unwrap_or(Json::Null);
    let (v, k) = match super::pyexpr::tag(&t) {
        "Attr" => (g("v"), obj("Const", &[("v", js(super::pyexpr::s(&t, "a")))])),
        "Sub" => (g("v"), g("s")),
        "Name" => return Ok(obj("Const", &[("v", Json::Bool(false))])),
        _ => return Err(juv_rt::terr!("delete : member expected (o.k / o[k])", "delete : membre attendu (o.k / o[k])")),
    };
    Ok(cmp(call(name("jdel"), vec![v, k]), "Is",
        obj("Const", &[("v", Json::Null)]))) // JS → bool
}

/// `(x := x±1)` — walrus de `++x`/`x++`.
pub(super) fn winc(e: Json, add: bool) -> Json {
    let u = obj("Const", &[("v", jn(1.0))]);
    let op = if add { "Add" } else { "Sub" };
    obj("Walrus", &[("n", js(super::pyexpr::s(&e, "id"))),
        ("v", bin(e, op, u))])
}

pub fn bit(p: &mut P) -> Result<Json, String> {
    let mut l = add(p)?;
    loop {
        p.nl_before_cont();
        let py = [("|", "BitOr"), ("&", "BitAnd"), ("^", "BitXor"),
            ("<<", "LShift"), (">>", "RShift"), (">>>", "!")]
            .iter().find(|(jsop, _)| p.at_op(jsop)).map(|(_, py)| *py);
        let Some(py) = py else { return Ok(l) };
        p.i += 1;
        p.nl();
        // `a >>> b` = décalage logique u32 → `ushr`.
        l = if py == "!" {
            call(name("ushr"), vec![l, add(p)?])
        } else {
            bin(l, py, add(p)?)
        };
    }
}

fn add(p: &mut P) -> Result<Json, String> {
    let mut l = mul(p)?;
    loop {
        p.nl_before_cont();
        let py = if p.at_op("+") {
            "Add"
        } else if p.at_op("-") {
            "Sub"
        } else {
            return Ok(l);
        };
        p.i += 1;
        p.nl();
        let r = mul(p)?;
        // JS `+` = concat if str/list, coerce none/bool → `jadd`.
        l = if py == "Add" { jadd2(l, r) } else { bin(l, py, r) };
    }
}

fn mul(p: &mut P) -> Result<Json, String> {
    let mut l = unary(p)?;
    loop {
        p.nl_before_cont();
        let py = match p.peek() {
            T::Op("*") => "Mult",
            T::Op("/") => "Div",
            T::Op("%") => "Mod",
            _ => return Ok(l),
        };
        p.i += 1;
        p.nl();
        l = bin(l, py, unary(p)?);
    }
}

/// `a ** b` droit-associatif (`a**b**c` = `a**(b**c)`).
fn pow(p: &mut P) -> Result<Json, String> {
    let l = postfix(p)?;
    p.nl_before_cont();
    if p.at_op("**") {
        p.i += 1;
        p.nl();
        return Ok(bin(l, "Pow", unary(p)?));
    }
    Ok(l)
}

fn unary(p: &mut P) -> Result<Json, String> {
    p.nl();
    for (jsop, py) in [("!", "Not"), ("-", "USub"), ("~", "Invert")] {
        if p.at_op(jsop) {
            p.i += 1;
            return Ok(obj("UnOp", &[("op", js(py)), ("v", unary(p)?)]));
        }
    }
    if p.at_op("+") { p.i += 1; return unary(p); }
    if p.kw("typeof") {
        p.i += 1;
        let v = unary(p)?;
        // `Name` → `jtypeof("x")` (unbound → "undefined", no err).
        if super::pyexpr::tag(&v) == "Name" {
            let id = super::pyexpr::s(&v, "id");
            return Ok(call(name("jtypeof"), vec![
                obj("Const", &[("v", js(&id))])]));
        }
        return Ok(call(name("jstype"), vec![v]));
    }
    // `await`/`async` transparent — synchronous bridges (like X1) ;
    // averti une fois (B16 : le nom rendu à l'exécution sinon).
    if p.kw("await") || p.kw("async") {
        p.i += 1;
        if !p.wasync {
            p.wasync = true;
            eprintln!("{}", juv_rt::terr!("ingest: async/await erased — juv is synchronous (v0)", "ingest : async/await effacé — juv est synchrone (v0)"));
        }
        return unary(p)
    }
    if p.kw("delete") { p.i += 1; return delete_of(unary(p)?) }
    if p.kw("void") {
        p.i += 1; // `void e` : évalue e, rend `none`.
        let n = obj("Const", &[("v", Json::Null)]);
        return Ok(obj("IfExp", &[("test", unary(p)?), ("b", n.clone()), ("o", n)]));
    }
    if p.at_op("++") || p.at_op("--") { // `++x` → walrus `(x := x±1)`
        let add = p.at_op("++");
        p.i += 1;
        let e = unary(p)?;
        if super::pyexpr::tag(&e) != "Name" {
            return Err(juv_rt::terr!("++/--: ident target expected", "++/-- : cible ident attendue"));
        }
        return Ok(winc(e, add));
    }
    pow(p)
}
