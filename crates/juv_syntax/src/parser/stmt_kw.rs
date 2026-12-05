//! Keywords : def, assign, if/elif/else, while, for.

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
        _ => return Err(p.err("nom de fonction attendu")),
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
                // `def f(*rest)` — collecte les args positionnels restants
                TokenKind::Star => {
                    match p.bump() {
                        TokenKind::Ident(n) => star = Some(n),
                        _ => return Err(p.err("nom attendu après *")),
                    }
                    // seul `**kw` peut suivre `*rest`
                    if p.eat(&TokenKind::Comma) {
                        if matches!(p.peek(), TokenKind::Pow) {
                            continue; // la boucle voit `**kw`
                        }
                        return Err(p.err("paramètre après *rest"));
                    }
                    break;
                }
                // `def f(**kw)` — collecte les kwargs en trop dans un dict
                TokenKind::Pow => {
                    match p.bump() {
                        TokenKind::Ident(n) => kw = Some(n),
                        _ => return Err(p.err("nom attendu après **")),
                    }
                    // **kw doit être le dernier paramètre
                    if p.eat(&TokenKind::Comma) {
                        return Err(p.err("paramètre après **kw"));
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
                                "paramètre sans défaut après un paramètre avec défaut",
                            ));
                        }
                        defaults.push(None);
                    }
                }
                _ => return Err(p.err("paramètre attendu")),
            }
            if !p.eat(&TokenKind::Comma) {
                break;
            }
        }
    }
    p.expect(&TokenKind::RParen)?;
    if p.eat(&TokenKind::Arrow) {
        parse_expr(p)?; // annotation de retour : lue, ignorée pour l'instant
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
        // Corps inline `if c: 1` : le elif/else est après un Newline.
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
            _ => return Err(p.err("variable de boucle attendue")),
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

/// `else:` après une boucle — s'exécute si pas de `break` (Python).
fn parse_loop_else(p: &mut Parser) -> Result<Option<Vec<Stmt>>, SyntaxError> {
    p.skip_newlines();
    if matches!(p.peek(), TokenKind::Else) {
        p.bump();
        Ok(Some(parse_body(p)?))
    } else {
        Ok(None)
    }
}


