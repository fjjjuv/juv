//! Boucles Lua + statement `a = e`/`f(…)` : `while`, `for`
//! numérique (`range(lo, hi + sign(st), st)` — signe gère le pas
//! négatif) et générique (`pairs`→`items`, `ipairs`→`enumerate`),
//! `repeat … until` (→ `while true` + `if cond break`).

use super::jsj::{bin, call, name, obj};
use super::jsl::T;
use super::lp::{block, P};
use juv_eval::json_parse::Json;

fn ncall(n: &str, a: Vec<Json>) -> Json {
    call(name(n), a)
}

/// `Const` numérique (`jn` nu n'est pas un nœud).
fn jnc(n: f64) -> Json {
    obj("Const", &[("v", Json::Num(n))])
}

fn end_kw(p: &mut P, w: &str) -> Result<(), String> {
    if !p.kw("end") {
        return Err(format!("`end` attendu ({w})"));
    }
    p.i += 1;
    Ok(())
}

/// `while c do … end`.
pub fn while_(p: &mut P) -> Result<Json, String> {
    p.i += 1;
    let c = super::lpe::expr(p, 0)?;
    p.nl();
    if !p.kw("do") {
        return Err("`do` attendu (while)".into());
    }
    p.i += 1;
    let b = block(p)?;
    end_kw(p, "while")?;
    Ok(obj("While", &[("test", c), ("body", Json::Arr(b)),
        ("ore", Json::Arr(vec![]))]))
}

/// `for i=a,b[,c]` → `range(a, b+sign)` ; `for k,v in pairs(t)`
/// → `items(t)`, `ipairs` → `enumerate`, autre expr → direct.
pub fn for_(p: &mut P) -> Result<Json, String> {
    p.i += 1;
    let mut tgs = vec![];
    loop {
        let T::Id(n) = p.bump() else {
            return Err("variable de for attendue".into());
        };
        tgs.push(name(&n));
        if !p.at_op(",") {
            break;
        }
        p.i += 1;
    }
    let tg = if tgs.len() == 1 {
        tgs.pop().unwrap()
    } else {
        obj("List", &[("elts", Json::Arr(tgs))])
    };
    p.nl();
    let mut ipairs1 = false;
    let it = if p.at_op("=") {
        // `for i = lo, hi [, step]` → `range(lo, hi+sign(step), step)`.
        p.i += 1;
        let lo = super::lpe::expr(p, 0)?;
        p.op(",")?;
        let hi = super::lpe::expr(p, 0)?;
        let (hi2, st) = if p.at_op(",") {
            p.i += 1;
            let s = super::lpe::expr(p, 0)?;
            (bin(hi, "Add", ncall("sign", vec![s.clone()])), Some(s))
        } else {
            (bin(hi, "Add", jnc(1.0)), None)
        };
        let mut a = vec![lo, hi2];
        if let Some(s) = st {
            a.push(s);
        }
        ncall("range", a)
    } else {
        if !p.kw("in") {
            return Err("`=` ou `in` attendu (for)".into());
        }
        p.i += 1;
        let e = super::lpe::expr(p, 0)?;
        // `pairs(t)` → `items(t)` ; `ipairs(t)` → `enumerate(t)`.
        match (
            super::pyexpr::tag(&e),
            super::pyexpr::get(&e, "f"),
        ) {
            ("Call", Some(f))
                if super::pyexpr::s(f, "id") == "pairs" =>
            {
                ncall("items", super::pyexpr::arr(&e, "a").to_vec())
            }
            ("Call", Some(f))
                if super::pyexpr::s(f, "id") == "ipairs" =>
            {
                // ipairs est 1-base → `i = i + 1` en tête de corps.
                ipairs1 = true;
                ncall("enumerate", super::pyexpr::arr(&e, "a").to_vec())
            }
            _ => e,
        }
    };
    p.nl();
    if !p.kw("do") {
        return Err("`do` attendu (for)".into());
    }
    p.i += 1;
    let mut b = block(p)?;
    if ipairs1 {
        // `i` = 1er nom de la cible `[i, v]`.
        if let Json::Arr(e) = super::pyexpr::get(&tg, "elts")
            .unwrap_or(&Json::Null)
        {
            if let Some(i_) = e.first() {
                let n = super::pyexpr::s(i_, "id").to_string();
                b.insert(0, obj("Assign", &[
                    ("tg", Json::Arr(vec![name(&n)])),
                    ("v", bin(name(&n), "Add", jnc(1.0)))]));
            }
        }
    }
    end_kw(p, "for")?;
    Ok(obj("For", &[("tg", tg), ("it", it),
        ("body", Json::Arr(b)), ("ore", Json::Arr(vec![]))]))
}

/// `repeat … until c` → `while true { … ; if c: break }`.
pub fn repeat_(p: &mut P) -> Result<Json, String> {
    p.i += 1;
    let mut b = block(p)?;
    if !p.kw("until") {
        return Err("`until` attendu (repeat)".into());
    }
    p.i += 1;
    let c = super::lpe::expr(p, 0)?;
    b.push(obj("If", &[("test", c),
        ("body", Json::Arr(vec![obj("Break", &[])])),
        ("ore", Json::Arr(vec![]))]));
    Ok(obj("While", &[
        ("test", obj("Const", &[("v", Json::Bool(true))])),
        ("body", Json::Arr(b)), ("ore", Json::Arr(vec![]))]))
}
