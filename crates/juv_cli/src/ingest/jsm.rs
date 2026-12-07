//! Renommages JS → builtins Juv (`jse`) : propriétés (`o.length`
//! → `len(o)`, `o.k` → `o["k"]`, `this.x` → `self.x`), méthodes
//! (`a.push(v)` → `push(a, v)`, `s.toUpperCase()` → `upper(s)`),
//! callees (`parseInt` → `int`, `console.log` → `print`, `Math.*`).

use super::jse::expr;
use super::jsj::{bin, call, cmp, jn, js, name, obj, P};
use juv_eval::json_parse::Json;

fn con(x: f64) -> Json {
    obj("Const", &[("v", jn(x))])
}
fn is_name(j: &Json, n: &str) -> bool {
    super::pyexpr::tag(j) == "Name" && super::pyexpr::s(j, "id") == n
}
pub(super) fn ncall(f: &str, a: Vec<Json>) -> Json {
    call(name(f), a)
}
fn sub(recv: Json, k: &str) -> Json {
    obj("Sub", &[("v", recv), ("s", obj("Const", &[("v", js(k))]))])
}
pub(super) fn args2(recv: Json, a: &[Json]) -> Vec<Json> {
    let mut v = vec![recv];
    v.extend_from_slice(a);
    v
}
pub(super) fn one(a: &[Json], m: &str) -> Result<Json, String> {
    a.first().cloned().ok_or_else(|| format!(".{m} attend un arg"))
}

/// `o.k` hors appel : `length` → `len`, `this.x`/`self.x` → Attr,
/// constantes nommées — sinon `o["k"]` (objets JS → dicts Juv).
pub fn prop(recv: Json, nm: &str) -> Json {
    if is_name(&recv, "Math") {
        let v = match nm {
            "PI" => 3.141592653589793, "E" => 2.718281828459045,
            "LN2" => 0.6931471805599453, "LN10" => 2.302585092994046,
            "LOG2E" => 1.4426950408889634, "LOG10E" => 0.4342944819032518,
            "SQRT2" => 1.4142135623730951, "SQRT1_2" => 0.7071067811865476,
            _ => f64::NAN,
        };
        if !v.is_nan() {
            return con(v);
        }
    }
    if is_name(&recv, "Number") {
        let inf = |s: &str| ncall("float", vec![obj("Const", &[("v", js(s))])]);
        return match nm {
            "MAX_SAFE_INTEGER" => con(9007199254740991.0),
            "MIN_SAFE_INTEGER" => con(-9007199254740991.0),
            "POSITIVE_INFINITY" => inf("inf"),
            "NEGATIVE_INFINITY" => inf("-inf"),
            "NaN" => inf("nan"),
            _ => sub(recv, nm),
        };
    }
    if is_name(&recv, "process") && nm == "argv" {
        return ncall("sys_args", vec![]);
    }
    if is_name(&recv, "self") {
        return obj("Attr", &[("v", recv), ("a", js(nm))]);
    }
    if nm == "length" {
        return ncall("len", vec![recv]);
    }
    sub(recv, nm)
}

/// `o.m(a…)` — receveurs nommés d'abord (Math/console/Object/…),
/// sinon table des méthodes d'instance.
pub fn method(
    p: &mut P,
    recv: Json,
    m: &str,
    oc: bool,
) -> Result<Json, String> {
    let a = args(p)?;
    if is_name(&recv, "console") {
        let f = match m {
            "log" | "info" | "debug" => "print",
            "warn" | "error" => "eprint",
            _ => return Err(format!("console.{m} v0")),
        };
        return Ok(ncall(f, a));
    }
    if is_name(&recv, "Math") {
        return Ok(match m {
            "floor" => ncall("floor", a), "ceil" => ncall("ceil", a),
            "abs" => ncall("abs", a), "sqrt" => ncall("sqrt", a),
            "round" => ncall("round", a), "max" => ncall("max", a),
            "min" => ncall("min", a), "sign" => ncall("sign", a),
            "pow" => bin(a[0].clone(), "Pow", a[1].clone()),
            _ => return Err(format!("Math.{m} v0")),
        });
    }
    if is_name(&recv, "Object") {
        return Ok(match m {
            "keys" => ncall("keys", a), "values" => ncall("values", a),
            "entries" => ncall("items", a),
            "assign" => return super::jsm2::oassign(&a),
            _ => return Err(format!("Object.{m} v0")),
        });
    }
    if is_name(&recv, "Array") && m == "isArray" {
        return Ok(ncall("isinstance", vec![one(&a, m)?, name("list")]));
    }
    if is_name(&recv, "JSON") && m == "stringify" {
        return Ok(ncall("str", a));
    }
    super::jsm2::inst(recv, m, &a, oc)
}

/// Lit `(...)` — args de l'appel `o.m(…)`.
fn args(p: &mut P) -> Result<Vec<Json>, String> {
    p.open(b'(')?;
    let mut a = vec![];
    while !p.at_p(b')') {
        a.push(expr(p)?);
        p.nl();
        if !p.at_op(",") {
            break;
        }
        p.i += 1;
        p.nl();
    }
    p.close(b')')?;
    Ok(a)
}

/// Callee nu (`f(a)` où f est un Name) — renommages de fonctions
/// globales JS ; inconnu → `f(a)` brut (erreur Juv naturelle).
pub fn callee(f: Json, a: Vec<Json>) -> Json {
    if super::pyexpr::tag(&f) == "Name" {
        match super::pyexpr::s(&f, "id") {
            "parseInt" => return ncall("int", a),
            "parseFloat" | "Number" => return ncall("float", a),
            "String" => return ncall("str", a),
            "Boolean" => return a.into_iter().next().unwrap_or(Json::Null),
            "isNaN" => {
                let x = a.into_iter().next().unwrap_or(Json::Null);
                return cmp(x.clone(), "NotEq", x);
            }
            "Array" => return ncall("list", a),
            _ => {}
        }
    }
    call(f, a)
}
