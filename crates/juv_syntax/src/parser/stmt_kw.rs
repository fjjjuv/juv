//! Keywords: def, assign, if/elif/else, while, for.

use super::expr::{parse_expr, parse_expr_or_tuple};
use super::stmt::parse_body;
use super::Parser;
use crate::ast::{Stmt, StmtKind};
use crate::token::TokenKind;
use crate::SyntaxError;

pub(crate) fn parse_def(p: &mut Parser) -> Result<StmtKind, SyntaxError> {
    p.bump(); // def
    let name = match p.bump() {
        TokenKind::Ident(n) => n,
        _ => return Err(p.err("expected function name")),
    };
    p.expect(&TokenKind::LParen)?;
    let mut params = Vec::new();
    let mut defaults = Vec::new();
    let mut seen_default = false;
    let mut star = None;
    let mut kw = None;
    if !matches!(p.peek(), TokenKind::RParen) {
        loop {
            match p.bump() {
                // `def f(*rest)` — collects the remaining positional args
                TokenKind::Star => {
                    match p.bump() {
                        TokenKind::Ident(n) => star = Some(n),
                        _ => return Err(p.err("expected name after *")),
                    }
                    // only `**kw` may follow `*rest`
                    if p.eat(&TokenKind::Comma) {
                        if matches!(p.peek(), TokenKind::Pow) {
                            continue; // the loop sees `**kw`
                        }
                        return Err(p.err("parameter after *rest"));
                    }
                    break;
                }
                // `def f(**kw)` — collects extra kwargs into a dict
                TokenKind::Pow => {
                    match p.bump() {
                        TokenKind::Ident(n) => kw = Some(n),
                        _ => return Err(p.err("expected name after **")),
                    }
                    // **kw must be the last parameter
                    if p.eat(&TokenKind::Comma) {
                        return Err(p.err("parameter after **kw"));
                    }
                    break;
                }
                TokenKind::Ident(n) => {
                    params.push(n);
                    if p.eat(&TokenKind::Assign) {
                        defaults.push(Some(parse_expr(p)?));
                        seen_default = true;
                    } else {
                        if seen_default {
                            return Err(p.err(
                                "parameter without default after one with default",
                            ));
                        }
                        defaults.push(None);
                    }
                }
                _ => return Err(p.err("expected parameter")),
            }
            if !p.eat(&TokenKind::Comma) {
                break;
            }
        }
    }
    p.expect(&TokenKind::RParen)?;
    if p.eat(&TokenKind::Arrow) {
        parse_expr(p)?; // return annotation: read, ignored for now
    }
    Ok(StmtKind::FnDef {
        name,
        params,
        defaults,
        star,
        kw,
        decorators: Vec::new(),
        body: parse_body(p)?,
    })
}

pub(crate) fn parse_if(p: &mut Parser) -> Result<Stmt, SyntaxError> {
    let sp = p.span();
    p.bump(); // if
    let cond = parse_expr(p)?;
    let mut arms = vec![(cond, parse_body(p)?)];
    let mut else_ = None;
    loop {
        // Inline body `if c: 1`: elif/else comes after a Newline.
        p.skip_newlines();
        match p.peek() {
            TokenKind::Elif => {
                p.bump();
                let c = parse_expr(p)?;
                arms.push((c, parse_body(p)?));
            }
            TokenKind::Else => {
                p.bump();
                else_ = Some(parse_body(p)?);
                break;
            }
            _ => break,
        }
    }
    Ok(Stmt::new(StmtKind::If { arms, else_ }, sp))
}

pub(crate) fn parse_while(p: &mut Parser) -> Result<Stmt, SyntaxError> {
    let sp = p.span();
    p.bump();
    let cond = parse_expr(p)?;
    let body = parse_body(p)?;
    let else_ = parse_loop_else(p)?;
    Ok(Stmt::new(StmtKind::While { cond, body, else_ }, sp))
}

pub(crate) fn parse_for(p: &mut Parser) -> Result<Stmt, SyntaxError> {
    let sp = p.span();
    p.bump();
    let mut vars = Vec::new();
    loop {
        match p.bump() {
            TokenKind::Ident(n) => vars.push(n),
            _ => return Err(p.err("expected loop variable")),
        }
        if !p.eat(&TokenKind::Comma) {
            break;
        }
    }
    p.expect(&TokenKind::In)?;
    let iter = parse_expr_or_tuple(p)?; // `for x in a, b:` (tuple)
    let body = parse_body(p)?;
    let else_ = parse_loop_else(p)?;
    Ok(Stmt::new(StmtKind::For { vars, iter, body, else_ }, sp))
}

/// `else:` after a loop — runs if no `break` (Python).
fn parse_loop_else(p: &mut Parser) -> Result<Option<Vec<Stmt>>, SyntaxError> {
    p.skip_newlines();
    if matches!(p.peek(), TokenKind::Else) {
        p.bump();
        Ok(Some(parse_body(p)?))
    } else {
        Ok(None)
    }
}
