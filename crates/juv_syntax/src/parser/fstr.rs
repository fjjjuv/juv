//! Parsing des f-strings : découpe `{expr}` / texte brut.

use super::parse_inline_expr;
use crate::ast::{Expr, ExprKind, FPart};
use crate::{Span, SyntaxError};

/// f"..." → découpe `{expr}` / texte ; chaque expr est re-parsée.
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
                        msg: "accolade non fermée dans f-string".into(),
                        span: sp,
                    });
                }
                if !lit.is_empty() {
                    parts.push(FPart::Lit(std::mem::take(&mut lit)));
                }
                parts.push(FPart::Expr(parse_inline_expr(&inner)?));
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
