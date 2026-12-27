//! f-string parsing: splits `{expr}` / raw text.

use super::parse_inline_expr;
use crate::ast::{Expr, ExprKind, FPart};
use crate::{Span, SyntaxError};

/// f"..." → splits `{expr}` / text; each expr is re-parsed.
pub(crate) fn parse_fstr(raw: &str, sp: Span) -> Result<Expr, SyntaxError> {
    let mut parts = Vec::new();
    let mut lit = String::new();
    let mut chars = raw.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '{' if chars.peek() == Some(&'{') => {
                chars.next();
                lit.push('{');
            }
            '{' => {
                let mut depth = 1;
                let mut inner = String::new();
                for c2 in chars.by_ref() {
                    if c2 == '{' {
                        depth += 1;
                    } else if c2 == '}' {
                        depth -= 1;
                        if depth == 0 {
                            break;
                        }
                    }
                    inner.push(c2);
                }
                if depth != 0 {
                    return Err(SyntaxError {
                        msg: "unclosed brace in f-string".into(),
                        span: sp,
                    });
                }
                if !lit.is_empty() {
                    parts.push(FPart::Lit(std::mem::take(&mut lit)));
                }
                parts.push(FPart::Expr(fstr_expr(&inner, sp)?));
            }
            '}' if chars.peek() == Some(&'}') => {
                chars.next();
                lit.push('}');
            }
            _ => lit.push(c),
        }
    }
    if !lit.is_empty() {
        parts.push(FPart::Lit(lit));
    }
    Ok(Expr::new(ExprKind::FStr(parts), sp))
}

/// `{expr[:spec][!conv]}` — repère `:`/`!` à profondeur 0 et hors
/// quotes ; `!r`/`!s`/`!a` conversion, `:spec` mini-format — le tout
/// desugaré en `jfmt(expr, spec, conv)` (builtin juv_rt).
fn fstr_expr(inner: &str, sp: Span) -> Result<Expr, SyntaxError> {
    let b: Vec<(usize, char)> = inner.char_indices().collect();
    let (mut depth, mut q) = (0i32, '\0');
    let (mut bang, mut colon) = (None, None);
    let mut k = 0;
    while k < b.len() {
        let (pos, c) = b[k];
        if q != '\0' {
            if c == '\\' {
                k += 2;
                continue;
            }
            if c == q {
                q = '\0';
            }
        } else {
            match c {
                '"' | '\'' => q = c,
                '(' | '[' | '{' => depth += 1,
                ')' | ']' | '}' => depth -= 1,
                ':' if depth == 0 => {
                    colon = Some(pos);
                    break;
                }
                '!' if depth == 0 => {
                    // `!=` n'est pas une conversion.
                    let (c1, c2) =
                        (b.get(k + 1).map(|x| x.1), b.get(k + 2).map(|x| x.1));
                    if matches!(c1, Some('r' | 's' | 'a'))
                        && matches!(c2, None | Some(':'))
                    {
                        bang = Some(pos);
                        if c2 == Some(':') {
                            colon = Some(b[k + 2].0);
                        }
                        break;
                    }
                }
                _ => {}
            }
        }
        k += 1;
    }
    let cut = bang.or(colon).unwrap_or(inner.len());
    let spec = colon.map_or("", |c| &inner[c + 1..]);
    let e = parse_inline_expr(&inner[..cut])?;
    if bang.is_none() && colon.is_none() {
        return Ok(e);
    }
    let conv = bang.map_or("", |p| match inner.as_bytes().get(p + 1) {
        Some(&b) => match b as char {
            'r' => "r",
            's' => "s",
            _ => "a",
        },
        None => "",
    });
    Ok(Expr::new(ExprKind::Call {
        func: Box::new(Expr::new(ExprKind::Ident("jfmt".into()), sp)),
        args: vec![
            e,
            Expr::new(ExprKind::Str(spec.to_string()), sp),
            Expr::new(ExprKind::Str(conv.to_string()), sp),
        ],
    }, sp))
}
