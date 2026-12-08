//! `for` 표준형 감지 — `(i=a; i<cmp> b; i<step>)` → `range` 인자.
//! `i<e`/`i<=e` 상승, `i>e`/`i>=e` 하강 ; `++`/`+=k` vs `--`/`-=k`
//! 로 부호를 정한다. Assign `i=i±k` / Aug `i±=k`/`i±±` 모두 인식.

use super::jsj::{bin, name, obj};
use juv_eval::json_parse::Json;

/// `(i = a; i <op> b; i <step>)` → `(nom, range)` ou None.
/// `i<e`/`i<=e` montant, `i>e`/`i>=e` descendant ; `++`/`+=k`
/// vs `--`/`-=k` donnent le signe.
pub fn range_form(
    init: &[Json],
    cond: &Option<Json>,
    step: &[Json],
) -> Result<Option<(String, Json)>, String> {
    let [i] = init else { return Ok(None) };
    let Some(cond) = cond else { return Ok(None) };
    let [s] = step else { return Ok(None) };
    let pe = super::pyexpr::get;
    // init : `Assign [Name i] v`
    if super::pyexpr::tag(i) != "Assign" {
        return Ok(None);
    }
    let Json::Arr(tg) = pe(i, "tg").unwrap_or(&Json::Null) else {
        return Ok(None);
    };
    let n = match tg.first() {
        Some(t) if super::pyexpr::tag(t) == "Name" =>
            super::pyexpr::s(t, "id").to_string(),
        _ => return Ok(None),
    };
    let a = pe(i, "v").cloned().unwrap_or(Json::Null);
    // cond : `Compare Name <op> e`
    if super::pyexpr::tag(cond) != "Compare"
        || super::pyexpr::tag(pe(cond, "l").unwrap_or(&Json::Null)) != "Name"
        || super::pyexpr::s(pe(cond, "l").unwrap(), "id") != n
    {
        return Ok(None);
    }
    let cop = match pe(cond, "ops") {
        Some(Json::Arr(o)) => match o.first() {
            Some(Json::Str(o)) => o.clone(),
            _ => return Ok(None),
        },
        _ => return Ok(None),
    };
    let e = match pe(cond, "cs") {
        Some(Json::Arr(c)) => c.first().cloned().unwrap_or(Json::Null),
        _ => return Ok(None),
    };
    // step : `Assign [Name i] (Bin i ±k)` ou `Aug`.
    let (up, k) = step_delta(s, &n).unwrap_or((true, None));
    let dir_up = matches!(cop.as_str(), "Lt" | "LtE");
    if up != dir_up {
        return Ok(None); // `i<x` + `i--` etc → while-générique
    }
    let one = super::clx::jnc(1.0);
    let stop = match cop.as_str() {
        "LtE" => bin(e, "Add", one),
        "GtE" => bin(e, "Sub", one),
        "Lt" | "Gt" => e,
        _ => return Ok(None),
    };
    let it = match k {
        Some(k) => {
            let k = if up { k } else { bin(super::clx::jnc(0.0), "Sub", k) };
            obj("Call", &[("f", name("range")),
                ("a", Json::Arr(vec![a, stop, k]))])
        }
        None if up => obj("Call", &[("f", name("range")),
            ("a", Json::Arr(vec![a, stop]))]),
        None => obj("Call", &[("f", name("range")),
            ("a", Json::Arr(vec![a, stop, super::clx::jnc(-1.0)]))]),
    };
    Ok(Some((n, it)))
}

/// `i++`/`i += k`(Aug) 또는 `i = i ± k`(Assign) →
/// `(up, Some(k))` ; `++`/`--`는 k=None(±1).
fn step_delta(s: &Json, n: &str) -> Option<(bool, Option<Json>)> {
    let pe = super::pyexpr::get;
    if super::pyexpr::tag(s) == "Aug" {
        if super::pyexpr::s(pe(s, "tg")?, "id") != n {
            return None;
        }
        return match super::pyexpr::s(s, "op") {
            "Add" => Some((true, delta_val(pe(s, "v")?))),
            "Sub" => Some((false, delta_val(pe(s, "v")?))),
            _ => None,
        };
    }
    if super::pyexpr::tag(s) != "Assign" {
        return None;
    }
    let v = pe(s, "v")?;
    if super::pyexpr::tag(v) != "BinOp"
        || super::pyexpr::s(pe(v, "l")?, "id") != n
    {
        return None;
    }
    match super::pyexpr::s(v, "op") {
        "Add" => Some((true, Some(pe(v, "r")?.clone()))),
        "Sub" => Some((false, Some(pe(v, "r")?.clone()))),
        _ => None,
    }
}

/// `i++`의 `1`은 생략(None) ; `i += k`는 `Some(k)`.
fn delta_val(v: &Json) -> Option<Json> {
    if super::pyexpr::tag(v) == "Const"
        && matches!(super::pyexpr::get(v, "v"), Some(Json::Num(x)) if *x == 1.0)
    {
        None
    } else {
        Some(v.clone())
    }
}
