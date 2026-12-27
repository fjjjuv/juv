//! Spec de format `{:…}` (mini-format Python, v0) :
//! `[[fill]align][sign][0][width][,|_][.prec][type]`
//! align `< > ^ =` ; sign `+ - espace` ; types
//! `d x X o b c e E f F g G % s`. Grouping `,`/`_`.
//! Utilisé par `fmt_args` (B3) et les f-strings (B1).

use crate::rt_value::RtValue;

/// Spec décomposé : (fill, align, sign, width, grouping, prec, type).
pub(crate) struct Spec {
    pub fill: char,
    pub align: char,
    pub sign: char,
    pub width: usize,
    pub grp: Option<char>,
    pub prec: Option<usize>,
    pub ty: Option<char>,
}

fn parse_spec(spec: &str) -> Result<Spec, String> {
    let bad =
        || crate::terr!("invalid format spec `{spec}`", "spec de format `{spec}` invalide");
    let c: Vec<char> = spec.chars().collect();
    let (mut i, mut fill, mut align) = (0usize, ' ', '>');
    if c.len() > 1 && matches!(c[1], '<' | '>' | '^' | '=') {
        fill = c[0];
        align = c[1];
        i = 2;
    } else if i < c.len() && matches!(c[i], '<' | '>' | '^' | '=') {
        align = c[i];
        i += 1;
    }
    let mut sign = '-';
    if i < c.len() && matches!(c[i], '+' | '-' | ' ') {
        sign = c[i];
        i += 1;
    }
    if i < c.len() && c[i] == '0' {
        // `0` padding → fill '0', align '=' (après le signe).
        if fill == ' ' && align == '>' {
            fill = '0';
            align = '=';
        }
        i += 1;
    }
    let mut width = 0usize;
    while i < c.len() && c[i].is_ascii_digit() {
        width = width * 10 + c[i].to_digit(10).unwrap() as usize;
        i += 1;
    }
    let grp = if i < c.len() && matches!(c[i], ',' | '_') {
        let g = c[i];
        i += 1;
        Some(g)
    } else {
        None
    };
    let mut prec = None;
    if i < c.len() && c[i] == '.' {
        i += 1;
        let mut p = 0usize;
        if i >= c.len() || !c[i].is_ascii_digit() {
            return Err(bad());
        }
        while i < c.len() && c[i].is_ascii_digit() {
            p = p * 10 + c[i].to_digit(10).unwrap() as usize;
            i += 1;
        }
        prec = Some(p);
    }
    let ty = if i < c.len() {
        let t = c[i];
        i += 1;
        Some(t)
    } else {
        None
    };
    if i < c.len() {
        return Err(bad());
    }
    Ok(Spec { fill, align, sign, width, grp, prec, ty })
}

/// `format(x, spec)` — corps signé puis padding.
pub(crate) fn apply_spec(v: &RtValue, spec: &str) -> Result<String, String> {
    let sp = parse_spec(spec)?;
    let bad =
        || crate::terr!("invalid format spec `{spec}`", "spec de format `{spec}` invalide");
    // Corps (sans signe ni padding).
    let (mut body, numeric) = match (v, sp.ty) {
        (RtValue::Int(n), t) => super::rfmt2::int_body(*n, t, &sp)?,
        (RtValue::Float(x), t) => super::rfmt2::flt_body(*x, t, &sp)?,
        (_, None) | (_, Some('s')) => {
            let mut s = v.to_string();
            if let Some(p) = sp.prec {
                s = s.chars().take(p).collect();
            }
            (s, false)
        }
        _ => return Err(bad()),
    };
    if numeric {
        if let Some(g) = sp.grp {
            body = super::rfmt2::group(&body, g);
        }
        // signe : `-` déjà dans body ; `+`/` ` ajoutés.
        let neg = body.starts_with('-');
        let sgn = if neg {
            "-"
        } else if sp.sign == '+' {
            "+"
        } else if sp.sign == ' ' {
            " "
        } else {
            ""
        };
        let b = body.trim_start_matches('-');
        body = format!("{sgn}{b}");
    }
    Ok(pad(&body, &sp, numeric))
}

fn pad(s: &str, sp: &Spec, numeric: bool) -> String {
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
