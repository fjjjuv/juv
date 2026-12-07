//! C-style `for(init;test;step)` (`jsp3`) : canonique
//! `for(let i=a;i<n;i+=k)` → `for i in range(a,n[,k])`
//! (décrément `i>n`/`i>=n` → step négatif) ; sinon dé-sucrage
//! `init; while(test){body; step}` (scope de `init` fuit — v0).

use super::jse::expr;
use super::jsj::{bin, call, jn, js, name, obj, P};
use super::jsp::suite;
use juv_eval::json_parse::Json;
use super::pyexpr::{arr, get, s, tag};

pub fn cfor(p: &mut P) -> Result<Vec<Json>, String> {
    let init = part(p)?;
    p.op(";")?;
    let test = if p.at_op(";") { None } else { Some(expr(p)?) };
    p.op(";")?;
    let step = part(p)?;
    p.close(b')')?;
    let mut body = suite(p)?;
    if let Some((tg, it)) = range_desugar(&init, &test, &step) {
        return Ok(vec![obj(
            "For",
            &[("tg", tg), ("it", it),
              ("body", Json::Arr(body)), ("ore", Json::Arr(vec![]))],
        )]);
    }
    body.extend(step);
    let w = obj(
        "While",
        &[("test", test.unwrap_or_else(|| obj("Const", &[("v", Json::Bool(true))]))),
          ("body", Json::Arr(body)), ("ore", Json::Arr(vec![]))],
    );
    let mut out = init;
    out.push(w);
    Ok(out)
}

/// Une partie de C-for : `let x=e`/`x=e`/`x++`… → stmts Json.
fn part(p: &mut P) -> Result<Vec<Json>, String> {
    p.nl();
    if p.at_op(";") || p.at_p(b')') {
        return Ok(vec![]);
    }
    if p.kw("let") || p.kw("const") || p.kw("var") {
        p.i += 1;
        p.nl();
        return super::jspd::decl(p);
    }
    let e = expr(p)?;
    match p.tail_of(e.clone())? {
        Some(t) => Ok(vec![t]),
        None => Ok(vec![
            unwinc(&e).unwrap_or_else(|| obj("ExprStmt", &[("v", e)])),
        ]),
    }
}

/// `(w(x, x±1) ∓1)` — wrap de `x++` en expression — re-détecté
/// ici (update de `for`) → `Aug(x, ±, 1)` pour `range_desugar`.
fn unwinc(e: &Json) -> Option<Json> {
    if tag(e) != "BinOp" {
        return None;
    }
    let w = get(e, "l")?;
    let inner = get(w, "v")?;
    if tag(w) != "Walrus" || tag(inner) != "BinOp" {
        return None;
    }
    let n = s(w, "n");
    let x = get(inner, "l")?;
    if tag(x) != "Name" || s(x, "id") != n {
        return None;
    }
    let one = |j: Option<&Json>| {
        matches!(j.and_then(|c| get(c, "v")), Some(Json::Num(v)) if *v == 1.0)
    };
    let py = match (s(inner, "op"), s(e, "op")) {
        ("Add", "Sub") => "Add",
        ("Sub", "Add") => "Sub",
        _ => return None,
    };
    if !one(get(inner, "r")) || !one(get(e, "r")) {
        return None;
    }
    Some(obj("Aug", &[("tg", x.clone()), ("op", js(py)),
        ("v", obj("Const", &[("v", jn(1.0))]))]))
}

/// `for(i=lo;i<hi;i+=k)` → `Some((tg, range(lo,hi[,k])))`.
/// `i<hi` → hi ; `i<=hi` → hi+1 ; `i>hi`/`i-=k` → range(lo,hi+1,-k) ;
/// `i>=hi`/`i-=k` → range(lo,hi,-k).
fn range_desugar(
    init: &[Json],
    test: &Option<Json>,
    step: &[Json],
) -> Option<(Json, Json)> {
    let t = test.as_ref()?;
    let [asg] = init else { return None };
    if tag(asg) != "Assign" {
        return None;
    }
    let [tg] = arr(asg, "tg") else { return None };
    if tag(tg) != "Name" {
        return None;
    }
    let i = s(tg, "id").to_string();
    let lo = get(asg, "v")?.clone();
    if tag(t) != "Compare" || s(get(t, "l")?, "id") != i {
        return None;
    }
    let op = match arr(t, "ops").first()? {
        Json::Str(o) => o.as_str(),
        _ => return None,
    };
    let hi = arr(t, "cs").first()?.clone();
    let [st] = step else { return None };
    if tag(st) != "Aug" || s(get(st, "tg")?, "id") != i {
        return None;
    }
    let stp = get(st, "v")?.clone();
    let strop = s(st, "op");
    let one = || obj("Const", &[("v", jn(1.0))]);
    let (lo, hi, neg) = match (op, strop) {
        ("Lt", "Add") => (lo, hi, false),
        ("LtE", "Add") => (lo, bin(hi, "Add", one()), false),
        ("Gt", "Sub") => (lo, bin(hi, "Add", one()), true),
        ("GtE", "Sub") => (lo, hi, true),
        _ => return None,
    };
    let k = if neg {
        obj("UnOp", &[("op", js("USub")), ("v", stp)])
    } else {
        stp
    };
    let mut a = vec![lo, hi];
    if !(tag(&k) == "Const"
        && matches!(get(&k, "v"), Some(Json::Num(n)) if *n == 1.0))
    {
        a.push(k);
    }
    Some((name(&i), call(name("range"), a)))
}
