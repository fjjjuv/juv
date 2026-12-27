//! `jreplace`/`jreplaceall`/`jsplit` — `replace`/`split` JS :
//! arg regex → moteur `jrem` (captures `$1`/`$&`/`$'`/`$``/`$$`,
//! groupes intercalés au split), arg str → littéral
//! (`replace` str = 1ʳᵉ occurrence, `replaceAll` = toutes).

use crate::jrem;
use crate::RtValue;
use std::sync::{Arc, Mutex};

use super::jrefns::{arg, re_of, s_of};

pub fn replace(a: &[RtValue], all: bool) -> Result<RtValue, String> {
    let s = s_of(arg(a, 0, "s.replace(a, b)")?);
    let rep = s_of(arg(a, 2, "s.replace(a, b)")?);
    match re_of(arg(a, 1, "s.replace(a, b)")?) {
        // `re` → regex (`g` flag forces all; else `all`).
        Ok((re, g)) => {
            let mut out = String::new();
            let mut pos = 0usize;
            let one = !(all || g);
            let mut n = 0usize;
            while pos <= s.len() {
                let Some(o) = jrem::exec(&re, &s, pos) else { break };
                out.extend(&s[pos..o.start]);
                subs(&rep, &s, &o, &mut out);
                let nx = if o.end > o.start { o.end } else { o.end + 1 };
                pos = nx;
                n += 1;
                if one || nx > s.len() {
                    break;
                }
            }
            if n == 0 {
                return Ok(RtValue::Str(s.iter().collect()));
            }
            out.extend(&s[pos.min(s.len())..]);
            Ok(RtValue::Str(out))
        }
        // Str → littéral (`Err` = ni dict-re ni str → propage).
        Err(e) => match arg(a, 1, "s.replace(a, b)")? {
            RtValue::Str(from) => {
                let (s2, f2): (String, String) =
                    (s.iter().collect(), from.chars().collect());
                Ok(RtValue::Str(if all {
                    s2.replace(&f2, &rep.iter().collect::<String>())
                } else {
                    s2.replacen(&f2, &rep.iter().collect::<String>(), 1)
                }))
            }
            _ => Err(e),
        },
    }
}

/// Substitutes `$$`/`$&`/`$n`/`$``/`$'` in `rep` for match `o`.
fn subs(rep: &[char], s: &[char], o: &jrem::Out, out: &mut String) {
    let mut i = 0;
    while i < rep.len() {
        if rep[i] != '$' || i + 1 >= rep.len() {
            out.push(rep[i]);
            i += 1;
            continue;
        }
        i += 1;
        match rep[i] {
            '$' => out.push('$'),
            '&' => out.extend(&s[o.start..o.end]),
            '`' => out.extend(&s[..o.start]),
            '\'' => out.extend(&s[o.end..]),
            c if c.is_ascii_digit() => {
                let n = c.to_digit(10).unwrap() as usize;
                if let Some(Some((a, b))) = o.caps.get(n) {
                    out.extend(&s[*a..*b]);
                }
            }
            c => {
                out.push('$');
                out.push(c);
            }
        }
        i += 1;
    }
}

pub fn jsplit(a: &[RtValue]) -> Result<RtValue, String> {
    let s = s_of(arg(a, 0, "s.split(sep?)")?);
    let st = |x: String| RtValue::Str(x);
    let list = |v: Vec<RtValue>| RtValue::List(Arc::new(Mutex::new(v)));
    let Some(sep) = a.get(1) else {
        return Ok(list(vec![st(s.iter().collect())]));
    };
    if let Ok((re, _)) = re_of(sep) {
        let mut v = vec![];
        let mut pos = 0usize;
        while pos <= s.len() {
            let Some(o) = jrem::exec(&re, &s, pos) else { break };
            v.push(st(s[pos..o.start].iter().collect()));
            // JS: captured groups interleaved in the result.
            for c in &o.caps[1..] {
                v.push(c.map_or(RtValue::None, |(a, b)| {
                    st(s[a..b].iter().collect())
                }));
            }
            pos = if o.end > o.start { o.end } else { o.end + 1 };
        }
        v.push(st(s[pos.min(s.len())..].iter().collect()));
        return Ok(list(v));
    }
    if let RtValue::Str(f) = sep {
        if f.is_empty() {
            return Ok(list(s.iter().map(|c| st(c.to_string())).collect()));
        }
        let s2: String = s.iter().collect();
        return Ok(list(
            s2.split(f.as_str()).map(|x| st(x.into())).collect(),
        ));
    }
    Ok(list(vec![st(s.iter().collect())]))
}

pub fn search(a: &[RtValue]) -> Result<RtValue, String> {
    let s = s_of(arg(a, 0, "s.search(re)")?);
    let (re, _) = re_of(arg(a, 1, "s.search(re)")?)?;
    Ok(RtValue::Int(
        jrem::exec(&re, &s, 0).map(|o| o.start as i64).unwrap_or(-1)))
}
