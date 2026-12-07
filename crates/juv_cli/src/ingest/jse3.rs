//! Bas de l'échelle Pratt JS : bitwise > additif > multiplicatif
//! > `**` (droite-assoc) > unaire > postfixe (`jse2`).

use super::jse2::postfix;
use super::jsj::{bin, call, cmp, jadd2, jn, js, name, obj, P};
use super::jsl::T;
use juv_eval::json_parse::Json;

/// `t` = le `jget(o, "k")` émis par `prop` pour `o.k` ?
fn is_get(t: &Json) -> bool {
    let f = super::pyexpr::get(t, "f").cloned().unwrap_or(Json::Null);
    super::pyexpr::tag(&f) == "Name" && super::pyexpr::s(&f, "id") == "jget"
}

/// `jget(o, "k")` (prop `o.k`) → `o["k"]` — position cible
/// (`o.k = v`, `+=`, `delete` : on n'assigne pas un appel).
pub(super) fn unget(t: Json) -> Json {
    if super::pyexpr::tag(&t) != "Call" || !is_get(&t) { return t }
    let a = super::pyexpr::arr(&t, "a");
    obj("Sub", &[("v", a.first().cloned().unwrap_or(Json::Null)),
        ("s", a.get(1).cloned().unwrap_or(Json::Null))])
}

/// `delete o.k`/`o[k]` → `(jdel(o, k) is none)` — `jdel` retourne
/// none (dict : `del` ; objet : champ = none), JS un booléen.
/// `delete x` (non-strict) → `false`.
pub(super) fn delete_of(t: Json) -> Result<Json, String> {
    let t = unget(t);
    let g = |f: &str| super::pyexpr::get(&t, f).cloned().unwrap_or(Json::Null);
    let (v, k) = match super::pyexpr::tag(&t) {
        "Attr" => (g("v"), obj("Const", &[("v", js(super::pyexpr::s(&t, "a")))])),
        "Sub" => (g("v"), g("s")),
        "Name" => return Ok(obj("Const", &[("v", Json::Bool(false))])),
        _ => return Err("delete : membre attendu (o.k / o[k])".into()),
    };
    let n = obj("Const", &[("v", Json::Null)]);
    Ok(cmp(call(name("jdel"), vec![v, k]), "Is", n))
}

/// `(x := x±1)` — walrus de pré-incrément `++x`/`x++` (`jse2`).
pub(super) fn winc(e: Json, add: bool) -> Json {
    let one = obj("Const", &[("v", jn(1.0))]);
    obj("Walrus", &[("n", js(super::pyexpr::s(&e, "id"))),
        ("v", bin(e, if add { "Add" } else { "Sub" }, one))])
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
        l = if py == "!" {
            // `a >>> b` JS = décalage logique u32 → `ushr(a, b)`.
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
        // `+` JS = concat si str/liste, coerce none/bool → `jadd`.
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
        // `jstype` : noms JS ("number"…), pas Juv ("int"…).
        return Ok(call(name("jstype"), vec![unary(p)?]));
    }
    if p.kw("await") || p.kw("async") {
        p.i += 1;
        return unary(p); // les ponts sont synchrones (comme X1)
    }
    if p.kw("delete") {
        p.i += 1;
        return delete_of(unary(p)?);
    }
    if p.kw("void") {
        p.i += 1; // `void e` : évalue e, rend `none`.
        let n = obj("Const", &[("v", Json::Null)]);
        return Ok(obj("IfExp", &[("test", unary(p)?), ("b", n.clone()), ("o", n)]));
    }
    if p.at_op("++") || p.at_op("--") {
        let add = p.at_op("++"); // `++x` → `__walrus(x, x+1)`
        p.i += 1;
        let e = unary(p)?;
        if super::pyexpr::tag(&e) != "Name" {
            return Err("++/-- : cible ident attendue".into());
        }
        return Ok(winc(e, add));
    }
    pow(p)
}
