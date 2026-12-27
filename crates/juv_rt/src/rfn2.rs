//! Helpers `rfn` : `fmt_args` (fmt `{}`/`{:..}`/`{N}`/`{{`/`}}`),
//! `is_err` (dict `{"_rerr":…}`).

use crate::RtValue;

/// Dict `{"_rerr": …}` = `Err(e)` allégé.
pub(crate) fn is_err(v: Option<&RtValue>) -> bool {
    if let Some(RtValue::Dict(d)) = v {
        d.lock()
            .unwrap()
            .contains_key(&crate::RtKey::Str("_rerr".into()))
    } else {
        false
    }
}

/// `fmt` with `{}`/`{:spec}`/`{N}`/`{name}` positional and
/// `{{`/`}}` literals → formatted string.
pub(crate) fn fmt_args(args: &[RtValue]) -> Result<String, String> {
    let Some(RtValue::Str(f)) = args.first() else {
        return args
            .iter()
            .map(|a| Ok(a.to_string()))
            .collect::<Result<String, _>>();
    };
    let b = f.as_bytes();
    let (mut out, mut ai, mut i) = (String::new(), 0usize, 0usize);
    while i < b.len() {
        match b[i] {
            b'{' if b.get(i + 1) == Some(&b'{') => {
                out.push('{');
                i += 2;
            }
            b'}' if b.get(i + 1) == Some(&b'}') => {
                out.push('}');
                i += 2;
            }
            b'{' => {
                let j = i + 1;
                let mut k = j;
                while k < b.len() && b[k] != b'}' {
                    k += 1;
                }
                if k >= b.len() {
                    return Err(crate::terr!("Rust format: unclosed `{{`", "format Rust `{{` non fermé"));
                }
                let spec = &f[j..k];
                // `{N}` = explicit index; `{}`/`{:…}`/`{name}` = next.
                let (idx, fspec) = match spec.split_once(':') {
                    Some((i, s)) => (i, Some(s)),
                    None => (spec, None),
                };
                let pos = idx.parse::<usize>().unwrap_or(ai);
                let a = args
                    .get(pos + 1)
                    .ok_or(crate::terr!("Rust format: missing argument", "format Rust : argument manquant"))?;
                ai = pos + 1;
                out.push_str(&match fspec {
                    Some(s) if !s.is_empty() => crate::rfmt::apply_spec_rust(a, s)?,
                    _ => a.to_string(),
                });
                i = k + 1;
            }
            c => {
                out.push(c as char);
                i += 1;
            }
        }
    }
    Ok(out)}

/// `jfmt(v, spec[, conv])` — impl du builtin (bras déplacé
/// de `rfn::call`, règle 150) ; `conv` = `r`/`s`/`a`.
pub(crate) fn jfmt(args: &[RtValue]) -> Result<RtValue, String> {
    match args {
        [v, RtValue::Str(spec)] => {
            crate::rfmt::apply_spec(v, spec).map(RtValue::Str)
        }
        [v, RtValue::Str(spec), RtValue::Str(conv)]
            if conv.is_empty() =>
        {
            crate::rfmt::apply_spec(v, spec).map(RtValue::Str)
        }
        [v, RtValue::Str(spec), RtValue::Str(conv)] => {
            let s = match conv.as_str() {
                "r" => repr_of(v),
                "a" => repr_of(v).chars().flat_map(|c| {
                    if c.is_ascii() { vec![c] } else {
                        c.escape_unicode().collect()
                    }
                }).collect(),
                _ => v.to_string(),
            };
            crate::rfmt::apply_spec(&RtValue::Str(s), spec)
                .map(RtValue::Str)
        }
        _ => Err(crate::terr!("jfmt expects (v, spec[, conv])", "jfmt attend (v, spec[, conv])")),
    }
}

/// `repr(v)` — `!r` f-string : strings entre quotes, reste tel quel.
fn repr_of(v: &RtValue) -> String {
    match v {
        RtValue::Str(s) => format!("{s:?}"),
        _ => v.to_string(),
    }
}
