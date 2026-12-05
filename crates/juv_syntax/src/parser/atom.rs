//! Atomes et suffixes : littéraux, identifiants, parenthèses, listes,
//! appels `f(...)`, suffixe `?`.

use super::expr::parse_expr;
use super::{parse_inline_expr, Parser};
use crate::ast::{Expr, ExprKind, FPart};
use crate::token::TokenKind;
use crate::{Span, SyntaxError};

/// Suffixes : appels `f(args)`, index `e[i]` et `expr?`, enchaînables.
pub fn parse_postfix(p: &mut Parser) -> Result<Expr, SyntaxError> {
    let mut e = parse_atom(p)?;
    loop {
        let sp = e.span;
        match p.peek() {
            TokenKind::LParen => e = parse_call(p, e, sp)?,
            TokenKind::LBracket => {
                p.bump();
                let idx = parse_expr(p)?;
                p.expect(&TokenKind::RBracket)?;
                e = Expr::new(
                    ExprKind::Index { obj: Box::new(e), index: Box::new(idx) },
                    sp,
                );
            }
            TokenKind::Question => {
                p.bump();
                e = Expr::new(ExprKind::Try(Box::new(e)), sp);
            }
            _ => break,
        }
    }
    Ok(e)
}

fn parse_call(p: &mut Parser, func: Expr, sp: Span) -> Result<Expr, SyntaxError> {
    p.bump(); // (
    let mut args = Vec::new();
    if !matches!(p.peek(), TokenKind::RParen) {
        loop {
            args.push(parse_expr(p)?);
            // virgule traînante autorisée : `f(a, b,)`
            if !p.eat(&TokenKind::Comma) || matches!(p.peek(), TokenKind::RParen) {
                break;
            }
        }
    }
    p.expect(&TokenKind::RParen)?;
    Ok(Expr::new(ExprKind::Call { func: Box::new(func), args }, sp))
}

fn parse_atom(p: &mut Parser) -> Result<Expr, SyntaxError> {
    let sp = p.span();
    let kind = match p.bump() {
        TokenKind::Int(v) => ExprKind::Int(v),
        TokenKind::Float(v) => ExprKind::Float(v),
        TokenKind::Str(s) => ExprKind::Str(s),
        TokenKind::FStr(raw) => return parse_fstr(&raw, sp),
        TokenKind::Bool(b) => ExprKind::Bool(b),
        TokenKind::NoneLit => ExprKind::NoneLit,
        TokenKind::Ident(name) => ExprKind::Ident(name),
        TokenKind::LParen => {
            let e = parse_expr(p)?;
            p.expect(&TokenKind::RParen)?;
            return Ok(e);
        }
        TokenKind::LBracket => return parse_list(p, sp),
        other => return Err(p.err(&format!("expression attendue, trouvé {other:?}"))),
    };
    Ok(Expr::new(kind, sp))
}

fn parse_list(p: &mut Parser, sp: Span) -> Result<Expr, SyntaxError> {
    let mut items = Vec::new();
    if !matches!(p.peek(), TokenKind::RBracket) {
        loop {
            items.push(parse_expr(p)?);
            if !p.eat(&TokenKind::Comma) || matches!(p.peek(), TokenKind::RBracket) {
                break;
            }
        }
    }
    p.expect(&TokenKind::RBracket)?;
    Ok(Expr::new(ExprKind::List(items), sp))
}

/// f"..." → découpe `{expr}` / texte ; chaque expr est re-parsée.
fn parse_fstr(raw: &str, sp: Span) -> Result<Expr, SyntaxError> {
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
