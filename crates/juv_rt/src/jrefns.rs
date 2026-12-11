//! Builtins regex JS (`jre`/`jrep*`/`jrem`) : `jre_new` → dict-objet
//! `{re, fl, source, flags, global, ignoreCase, multiline}` ;
//! `jre_test`/`jre_exec`/`jre_all` (re, s) ; `jmatch`/`jmatchall`/
//! `jsearch`/`jreplace*`/`jsplit` (s, arg) — sémantique JS.

use crate::jre::Re;
use crate::jrem::{self, Out};
use crate::rt_value::RtKey;
use crate::RtValue;
use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};

pub const RE_FNS: &[&str] = &[
    "jre_new", "jre_test", "jre_exec", "jre_all", "jmatch",
    "jmatchall", "jsearch", "jreplace", "jreplaceall", "jsplit",
];

pub fn call_re(name: &str, args: &[RtValue]) -> Result<RtValue, String> {
    match name {
        "jre_new" => jre_new(args),
        "jre_test" => test(args),
        "jre_exec" => exec(args),
        "jre_all" => all(args),
        "jmatch" => jmatch(args, false),
        "jmatchall" => jmatch(args, true),
        "jsearch" => search(args),
        "jreplace" => crate::jrefns2::replace(args, false),
        "jreplaceall" => crate::jrefns2::replace(args, true),
        "jsplit" => crate::jrefns2::jsplit(args),
        _ => Err(crate::terr!("unknown builtin '{name}'", "builtin inconnu '{name}'")),
    }
}

/// Dict-objet RegExp (`re.source`/`re.flags` lisibles via `jget`).
fn re_val(pat: &str, fl: &str) -> Result<RtValue, String> {
    super::jre::parse(pat, fl)?;
    let mut m = BTreeMap::new();
    for (k, v) in [
        ("re", pat.into()), ("fl", fl.into()),
        ("source", pat.into()), ("flags", fl.into()),
    ] {
        m.insert(RtKey::Str(k.into()), RtValue::Str(v));
    }
    for (k, c) in [("global", 'g'), ("ignoreCase", 'i'), ("multiline", 'm')] {
        m.insert(RtKey::Str(k.into()), RtValue::Bool(fl.contains(c)));
    }
    Ok(RtValue::Dict(Arc::new(Mutex::new(m))))
}

fn jre_new(a: &[RtValue]) -> Result<RtValue, String> {
    let pat = st_of(a.first().ok_or(crate::terr!("RegExp expects (pat, flags?)", "RegExp attend (pat, flags?)"))?);
    re_val(&pat, &a.get(1).map(st_of).unwrap_or_default())
}

/// `(Re, g?)` — dict `{re, fl}` ou `Str` (motif brut, `s.match("a.c")`).
pub(super) fn re_of(v: &RtValue) -> Result<(Re, bool), String> {
    let (pat, fl) = match v {
        RtValue::Str(p) => (p.clone(), String::new()),
        RtValue::Dict(d) => {
            let m = d.lock().unwrap();
            let g = |k: &str| match m.get(&RtKey::Str(k.into())) {
                Some(RtValue::Str(s)) => s.clone(),
                _ => String::new(),
            };
            (g("re"), g("fl"))
        }
        _ => return Err(crate::terr!("regex expected, got {}", "regex attendue, reçu {}", v.type_name())),
    };
    if pat.is_empty() && !matches!(v, RtValue::Str(_)) {
        return Err(crate::terr!("invalid regex (missing 're' key)", "regex invalide (clé 're' manquante)"));
    }
    Ok((super::jre::parse(&pat, &fl)?, fl.contains('g')))
}

pub(super) fn s_of(v: &RtValue) -> Vec<char> {
    st_of(v).chars().collect()
}

pub(super) fn st_of(v: &RtValue) -> String {
    match v {
        RtValue::Str(s) => s.clone(),
        _ => format!("{v}"),
    }
}

pub(super) fn arg<'a>(args: &'a [RtValue], i: usize, sig: &str)
    -> Result<&'a RtValue, String> {
    args.get(i).ok_or_else(|| crate::terr!("{sig}: missing arg {i}", "{sig} : arg {i} manquant"))
}

/// `[whole, g1, …, gn]` = forme `re.exec(s)` JS (None → `none`).
fn out_list(o: &Out, s: &[char]) -> Vec<RtValue> {
    o.caps.iter().map(|c| c.map_or(RtValue::None, |(a, b)|
        RtValue::Str(s[a..b].iter().collect()))).collect()
}

/// `(re, s)` from `args[0..2]` — the re-first builtins.
fn rs(a: &[RtValue], sig: &str) -> Result<(Re, Vec<char>), String> {
    Ok((re_of(arg(a, 0, sig)?)?.0, s_of(arg(a, 1, sig)?)))
}

fn test(a: &[RtValue]) -> Result<RtValue, String> {
    let (re, s) = rs(a, "jre_test(re, s)")?;
    Ok(RtValue::Bool(jrem::exec(&re, &s, 0).is_some()))
}

fn exec(a: &[RtValue]) -> Result<RtValue, String> {
    let (re, s) = rs(a, "jre_exec(re, s)")?;
    Ok(match jrem::exec(&re, &s, 0) {
        Some(o) => RtValue::List(Arc::new(Mutex::new(out_list(&o, &s)))),
        None => RtValue::None,
    })
}

fn all(a: &[RtValue]) -> Result<RtValue, String> {
    let (re, s) = rs(a, "jre_all(re, s)")?;
    let v = jrem::all(&re, &s).iter().map(|o|
        RtValue::Str(s[o.start..o.end].iter().collect())).collect();
    Ok(RtValue::List(Arc::new(Mutex::new(v))))
}

/// `s.match(re)` — `g` → list of whole matches, else exec-list.
/// `jmatchall` → list of exec-lists.
fn jmatch(a: &[RtValue], all_g: bool) -> Result<RtValue, String> {
    let s = s_of(arg(a, 0, "s.match(re)")?);
    let (re, g) = re_of(arg(a, 1, "s.match(re)")?)?;
    let ls = jrem::all(&re, &s);
    let vl = |f: fn(&Out, &[char]) -> RtValue| -> Vec<RtValue> {
        ls.iter().map(|o| f(o, &s)).collect()
    };
    if all_g {
        let v = vl(|o, s| RtValue::List(Arc::new(Mutex::new(out_list(o, s)))));
        return Ok(RtValue::List(Arc::new(Mutex::new(v))));
    }
    if g {
        let v = vl(|o, s| RtValue::Str(s[o.start..o.end].iter().collect()));
        return Ok(RtValue::List(Arc::new(Mutex::new(v))));
    }
    match jrem::exec(&re, &s, 0) {
        Some(o) => Ok(RtValue::List(Arc::new(Mutex::new(out_list(&o, &s))))),
        None => Ok(RtValue::None),
    }
}

fn search(a: &[RtValue]) -> Result<RtValue, String> {
    let s = s_of(arg(a, 0, "s.search(re)")?);
    let (re, _) = re_of(arg(a, 1, "s.search(re)")?)?;
    Ok(RtValue::Int(
        jrem::exec(&re, &s, 0).map(|o| o.start as i64).unwrap_or(-1)))
}
