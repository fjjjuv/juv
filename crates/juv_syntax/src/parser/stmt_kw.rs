//! Keywords : def, assign, if/elif/else, while, for.

use super::expr::parse_expr;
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
    if !matches!(p.peek(), TokenKind::RParen) {
        loop {
            match p.bump() {
                TokenKind::Ident(n) => params.push(n),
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
    Ok(StmtKind::FnDef { name, params, body: parse_body(p)? })
}

pub(crate) fn parse_assign(p: &mut Parser, mutable: bool) -> Result<StmtKind, SyntaxError> {
    let name = match p.bump() {
        TokenKind::Ident(n) => n,
        _ => return Err(p.err("identifiant attendu")),
    };
    if p.eat(&TokenKind::Colon) {
        parse_expr(p)?; // annotation de type : lue, ignorée pour l'instant
    }
    p.expect(&TokenKind::Assign)?;
    // `a = b = v` — cibles supplémentaires `Ident =` en chaîne
    let mut names = vec![name];
    while matches!(p.peek(), TokenKind::Ident(_))
        && matches!(p.peek_n(1), TokenKind::Assign)
    {
        match p.bump() {
            TokenKind::Ident(n) => names.push(n),
            _ => unreachable!(),
        }
        p.bump(); // '='
    }
    let value = parse_expr(p)?;
    if names.len() == 1 {
        Ok(StmtKind::Assign { name: names.pop().unwrap(), mutable, value })
    } else {
        Ok(StmtKind::MultiAssign { names, mutable, value })
    }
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
    Ok(Stmt::new(StmtKind::While { cond, body: parse_body(p)? }, sp))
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
    let iter = parse_expr(p)?;
    Ok(Stmt::new(StmtKind::For { vars, iter, body: parse_body(p)? }, sp))
}
