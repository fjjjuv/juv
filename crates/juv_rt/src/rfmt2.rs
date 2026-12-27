//! Formatteurs numeriques pour `rfmt` : corps `int`/`float`,
//! `g`/`e`/`f`/`%`, exponent Python-like, grouping `,`/`_`.

use super::rfmt::Spec;

pub(super) fn int_body(n: i64, ty: Option<char>, sp: &Spec) -> Result<(String, bool), String> {
    let bad =
        || crate::terr!("invalid spec for int", "spec invalide pour int");
    let s = match ty {
        None | Some('d') | Some('n') | Some('s') => n.to_string(),
        Some('x') => format!("{n:x}"),
        Some('X') => format!("{n:X}"),
        Some('o') => format!("{n:o}"),
        Some('b') => format!("{n:b}"),
        Some('c') => {
            return char::from_u32(n as u32)
                .map(|c| (c.to_string(), false))
                .ok_or_else(bad)
        }
        Some('e' | 'E' | 'f' | 'F' | 'g' | 'G' | '%') => {
            return Ok((float_typed(n as f64, ty.unwrap(), sp), true))
        }
        _ => return Err(bad()),
    };
    Ok((s, true))
}

pub(super) fn flt_body(
    x: f64,
    ty: Option<char>,
    sp: &Spec,
    rust_fmt: bool,
) -> Result<(String, bool), String> {
    match ty {
        Some('d' | 'x' | 'X' | 'o' | 'b' | 'c' | 's') => Err(crate::terr!(
            "spec `{ty:?}` invalid for float", "spec `{ty:?}` invalide pour float")),
        // rformat (Rust `format!`) : `{:.N}` = N décimales fixes
        // (sinon `g` = chiffres significatifs, voir f-strings).
        None if rust_fmt => Ok((match sp.prec {
            Some(p) => format!("{x:.p$}"),
            None => g_fmt(x, 6),
        }, true)),
        _ => Ok((float_typed(x, ty.unwrap_or('g'), sp), true)),
    }
}

fn float_typed(x: f64, ty: char, sp: &Spec) -> String {
    let p = sp.prec.unwrap_or(6);
    match ty {
        'f' | 'F' => format!("{x:.p$}"),
        'e' => fix_exp(format!("{x:.p$e}")),
        'E' => fix_exp(format!("{x:.p$E}")).to_uppercase(),
        '%' => format!("{:.p$}%", x * 100.0),
        _ => g_fmt(x, p),
    }
}

/// `1.2e3` (Rust) → `1.20e+03` (Python-like).
fn fix_exp(s: String) -> String {
    if let Some((m, e)) = s.split_once('e') {
        let e: i32 = e.parse().unwrap_or(0);
        format!("{m}e{}{e:02}", if e < 0 { "-" } else { "+" })
    } else {
        s
    }
}

/// `g` : décimales significatives, notation selon l'ordre de grandeur.
fn g_fmt(x: f64, prec: usize) -> String {
    if !x.is_finite() {
        return x.to_string();
    }
    if x == 0.0 {
        return "0".into();
    }
    let p = prec.max(1);
    let e = x.abs().log10().floor() as i32;
    if e < -4 || e >= p as i32 {
        return fix_exp(trim_f(format!("{:.*e}", p - 1, x)));
    }
    let d = (p as i32 - 1 - e).max(0) as usize;
    trim_f(format!("{x:.d$}"))
}

/// Trailing zeros/point après `f`/`g`.
fn trim_f(s: String) -> String {
    let (m, e) = s.split_once('e').map(|(a, b)| (a.to_string(), format!("e{b}")))
        .unwrap_or((s, String::new()));
    if !m.contains('.') {
        return format!("{m}{e}");
    }
    let m = m.trim_end_matches('0').trim_end_matches('.').to_string();
    format!("{m}{e}")
}

/// Padding/alignement final (`pad` — déplacé de rfmt.rs, règle 150).
pub(super) fn pad(s: &str, sp: &Spec, numeric: bool) -> String {
    let w = s.chars().count();
    if w >= sp.width {
        return s.to_string();
    }
    let n = sp.width - w;
    match sp.align {
        '<' => format!("{s}{}", sp.fill.to_string().repeat(n)),
        '^' => {
            let (l, r) = (n / 2, n - n / 2);
            format!("{}{s}{}", sp.fill.to_string().repeat(l),
                sp.fill.to_string().repeat(r))
        }
        '=' if numeric => {
            let (sgn, b) = s.split_at(if s.starts_with('-')
                || s.starts_with('+') || s.starts_with(' ')
            {
                1
            } else {
                0
            });
            format!("{sgn}{}{b}", sp.fill.to_string().repeat(n))
        }
        _ => format!("{}{s}", sp.fill.to_string().repeat(n)),
    }
}

/// `,`/`_` — groupe par 3 les digits entiers.
pub(super) fn group(s: &str, g: char) -> String {
    let (sgn, rest) = s.strip_prefix('-').map_or(("", s), |r| ("-", r));
    let (int, frac) = rest.split_once('.').unwrap_or((rest, ""));
    let mut out = String::new();
    for (k, c) in int.chars().enumerate() {
        if k > 0 && (int.len() - k) % 3 == 0 {
            out.push(g);
        }
        out.push(c);
    }
    format!("{sgn}{out}{}{frac}", if frac.is_empty() { "" } else { "." })
}
