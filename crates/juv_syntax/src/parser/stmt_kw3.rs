//! Structural keywords: class, match, decorators.

use super::expr::{parse_expr, parse_or_expr};
use super::stmt::parse_body;
use super::Parser;
use crate::ast::{Stmt, StmtKind};
use crate::token::TokenKind;
use crate::SyntaxError;

/// `class Name(Base):` — single inheritance (expr: class value).
pub(crate) fn parse_class(p: &mut Parser) -> Result<StmtKind, SyntaxError> {
    p.bump(); // class
    let name = match p.bump() {
        TokenKind::Ident(n) => n,
        other => {
            return Err(p.err(&format!("expected class name, got {other:?}")))
        }
    };
    let base = if p.eat(&TokenKind::LParen) {
        let b = parse_expr(p)?;
        p.expect(&TokenKind::RParen)?;
        Some(b)
    } else {
        None
    };
    Ok(StmtKind::Class {
        name,
        base,
        decorators: Vec::new(),
        body: parse_body(p)?,
    })
}

/// `match e:` + `case pat [if g]:` blocks — pattern = expression:
/// `_` wildcard, `x` capture, `[p, ..]` destructuring, literal = equal.
pub(crate) fn parse_match(p: &mut Parser) -> Result<Stmt, SyntaxError> {
    let sp = p.span();
    p.bump(); // match
    let subject = parse_expr(p)?;
    p.expect(&TokenKind::Colon)?;
    p.expect(&TokenKind::Newline)?;
    p.expect(&TokenKind::Indent)?;
    let mut arms = Vec::new();
    loop {
        p.skip_newlines();
        if !matches!(p.peek(), TokenKind::Case) {
            break;
        }
        p.bump(); // case
        // Alternatives `case 1, 2:` — one arm per pattern (sharing
        // guard and body). `[a, b]` stays a list pattern.
        let mut pats = vec![parse_or_expr(p)?];
        while p.eat(&TokenKind::Comma) {
            if matches!(
                p.peek(),
                TokenKind::Colon | TokenKind::If | TokenKind::Newline
            ) {
                break;
            }
            pats.push(parse_or_expr(p)?);
        }
        // `case pat if g:` — optional guard (Python 3.10)
        let guard = if p.eat(&TokenKind::If) {
            Some(parse_expr(p)?)
        } else {
            None
        };
        let body = parse_body(p)?;
        for pat in pats {
            arms.push((pat, guard.clone(), body.clone()));
        }
    }
    p.eat(&TokenKind::Dedent);
    if arms.is_empty() {
        return Err(p.err("match without case"));
    }
    Ok(Stmt::new(StmtKind::Match { subject, arms }, sp))
}

/// `with expr [as name]:` — enter()/exit(err) protocol on the object.
pub(crate) fn parse_with(p: &mut Parser) -> Result<Stmt, SyntaxError> {
    let sp = p.span();
    p.bump(); // with
    let expr = parse_expr(p)?;
    let name = if p.eat(&TokenKind::As) {
        match p.bump() {
            TokenKind::Ident(n) => Some(n),
            other => {
                return Err(p.err(&format!(
                    "expected name after as, got {other:?}"
                )))
            }
        }
    } else {
        None
    };
    Ok(Stmt::new(StmtKind::With { expr, name, body: parse_body(p)? }, sp))
}

/// `@d1 @d2` + `def`/`class` — decorators, closest first.
pub(crate) fn parse_decorated(p: &mut Parser) -> Result<StmtKind, SyntaxError> {
    let mut decs = Vec::new();
    while matches!(p.peek(), TokenKind::At) {
        p.bump();
        decs.push(parse_expr(p)?);
        if !matches!(p.peek(), TokenKind::Newline) {
            return Err(p.err("decorator must be alone on its line"));
        }
        p.skip_newlines();
    }
    let mut kind = match p.peek() {
        TokenKind::Def => super::stmt_kw::parse_def(p)?,
        TokenKind::Class => parse_class(p)?,
        _ => return Err(p.err("decorator without def/class")),
    };
    match &mut kind {
        StmtKind::FnDef { decorators, .. } => *decorators = decs,
        StmtKind::Class { decorators, .. } => *decorators = decs,
        _ => unreachable!(),
    }
    Ok(kind)
}
