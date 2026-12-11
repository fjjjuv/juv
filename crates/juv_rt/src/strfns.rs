//! String builtins: split, strip, replace, startswith, endswith.

use crate::RtValue;

/// Names handled by this module (dispatch in `call_builtin`).
pub const STR_FNS: &[&str] = &[
    "split", "strip", "replace", "startswith", "endswith",
    "find", "count", "lstrip", "rstrip",
];

/// String builtin dispatch.
pub fn call_strfn(name: &str, args: &[RtValue]) -> Result<RtValue, String> {
    match name {
        "split" => split(args),
        "strip" => one_str(args, |s| s.trim().to_string()),
        "lstrip" => one_str(args, |s| s.trim_start().to_string()),
        "rstrip" => one_str(args, |s| s.trim_end().to_string()),
        "replace" => replace(args),
        "startswith" => pred2(args, |s, p| s.starts_with(p)),
        "endswith" => pred2(args, |s, p| s.ends_with(p)),
        // `find(s, sub)` → index byte→char ou -1 ; `count(s, sub)` → occurrences
        "find" => match args {
            [RtValue::Str(s), RtValue::Str(sub)] => Ok(RtValue::Int(
                s.find(sub.as_str())
                    .map(|b| s[..b].chars().count() as i64)
                    .unwrap_or(-1),
            )),
            _ => Err("find attend (str, str)".into()),
        },
        "count" => match args {
            [RtValue::Str(s), RtValue::Str(sub)] => Ok(RtValue::Int(if sub.is_empty() {
                s.chars().count() as i64 + 1
            } else {
                s.matches(sub.as_str()).count() as i64
            })),
            _ => Err("count attend (str, str)".into()),
        },
        _ => Err(format!("strfn inconnu '{name}'")),
    }
}

/// `split(s)` → words (spaces); `split(s, sep)` → exact separator.
fn split(args: &[RtValue]) -> Result<RtValue, String> {
    match args {
        [RtValue::Str(s)] => Ok(RtValue::list(
            s.split_whitespace()
                .map(|w| RtValue::Str(w.to_string()))
                .collect(),
        )),
        [RtValue::Str(s), RtValue::Str(sep)] => Ok(RtValue::list(
            s.split(sep.as_str())
                .map(|w| RtValue::Str(w.to_string()))
                .collect(),
        )),
        [v, ..] => Err(format!("split attend str, reçu {}", v.type_name())),
        _ => Err("split attend (str, sep?)".into()),
    }
}

/// `replace(s, from, to)` — global replacement.
fn replace(args: &[RtValue]) -> Result<RtValue, String> {
    match args {
        [RtValue::Str(s), RtValue::Str(from), RtValue::Str(to)] => {
            Ok(RtValue::Str(s.replace(from.as_str(), to)))
        }
        _ => Err("replace attend (str, de, vers)".into()),
    }
}

/// Two-string predicate: `startswith(s, prefix)` etc.
fn pred2(
    args: &[RtValue],
    f: impl Fn(&str, &str) -> bool,
) -> Result<RtValue, String> {
    match args {
        [RtValue::Str(a), RtValue::Str(b)] => Ok(RtValue::Bool(f(a, b))),
        _ => Err("attendu (str, str)".into()),
    }
}

/// One string → one string.
fn one_str(
    args: &[RtValue],
    f: impl Fn(&str) -> String,
) -> Result<RtValue, String> {
    match args {
        [RtValue::Str(s)] => Ok(RtValue::Str(f(s))),
        [v] => Err(format!("attendu str, reçu {}", v.type_name())),
        _ => Err("attendu 1 arg".into()),
    }
}
