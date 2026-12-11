//! Renommages JS → builtins Juv (`jse`) : propriétés (`o.length`
//! → `len(o)`, `o.k` → `o["k"]`, `this.x` → `self.x`), méthodes
//! (`a.push(v)` → `push(a, v)`, `s.toUpperCase()` → `upper(s)`),
//! callees (`parseInt` → `int`, `console.log` → `print`, `Math.*`).

use super::jse::expr;
use super::jsj::{call, jn, js, name, obj, P};
use juv_eval::json_parse::Json;

fn con(x: f64) -> Json {
    obj("Const", &[("v", jn(x))])
}
pub(super) fn is_name(j: &Json, n: &str) -> bool {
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
    a.first().cloned().ok_or_else(|| juv_rt::terr!(".{m} expects an arg", ".{m} attend un arg"))
}

/// `o.k` outside a call: `length` → `len`, `this.x`/`self.x` → Attr,
/// named constants — else `o["k"]` (JS objects → Juv dicts).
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
    // `.size` (Map/Set) → `len` gardé (`jsm4::sizep`).
    if nm == "size" { return super::jsm4::sizep(recv, nm); }
    if nm == "length" { return ncall("len", vec![recv]); }
    // `o.k` → `jget(o, "k")`: dict AND object (fields); key
    // absent → `none` = `undefined` (JS doesn't throw).
    ncall("jget", vec![recv, obj("Const", &[("v", js(nm))])])
}

/// `o.m(a…)` — receveurs nommés d'abord (Math/console/Object/…),
/// else instance methods table.
pub fn method(
    p: &mut P,
    recv: Json,
    m: &str,
    oc: bool,
) -> Result<Json, String> {
    let a = args(p)?;
    if let Some(r) = super::jsm4::named(&recv, m, &a)? {
        return Ok(r);
    }
    super::jsm2::inst(recv, m, &a, oc)
}

/// Reads `(...)` — args of the `o.m(…)` call.
fn args(p: &mut P) -> Result<Vec<Json>, String> {
    p.open(b'(')?;
    let mut a = vec![];
    while !p.at_p(b')') {
        if p.at_op("...") {
            p.i += 1;
            a.push(obj("Star", &[("v", expr(p)?)]));
        } else {
            a.push(expr(p)?);
        }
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

/// Bare callee (`f(a)` where f is a Name) — see `jsm2::callee`.
pub fn callee(f: Json, a: Vec<Json>) -> Json {
    super::jsm2::callee(f, a)
}
