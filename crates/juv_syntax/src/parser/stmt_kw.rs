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
    if !matches!(p.peek(), TokenKind::RParen) {
        loop {
            match p.bump() {
                // `def f(*rest)` — collecte les args positionnels restants
                TokenKind::Star => {
                    match p.bump() {
                        TokenKind::Ident(n) => star = Some(n),
                        _ => return Err(p.err("nom attendu après *")),
                    }
                    // *rest doit être le dernier paramètre
                    if p.eat(&TokenKind::Comma) {
                        return Err(p.err("paramètre après *rest"));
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
        decorators: Vec::new(),
        body: parse_body(p)?,
    })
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
    let value = parse_expr_or_tuple(p)?; // `x = 1, 2` → tuple (liste)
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

/// `try: body except e: handler finally: always` — except sans var
/// possible ; except optionnel si finally présent.
pub(crate) fn parse_try(p: &mut Parser) -> Result<Stmt, SyntaxError> {
    let sp = p.span();
    p.bump(); // try
    let body = parse_body(p)?;
    let mut err_var = None;
    let mut handler = Vec::new();
    let mut finally_ = None;
    loop {
        p.skip_newlines();
        match p.peek() {
            TokenKind::Except => {
                p.bump();
                if let TokenKind::Ident(n) = p.peek() {
                    err_var = Some(n.clone());
                    p.bump();
                }
                handler = parse_body(p)?;
            }
            TokenKind::Finally => {
                p.bump();
                finally_ = Some(parse_body(p)?);
                break;
            }
            _ => break,
        }
    }
    if handler.is_empty() && finally_.is_none() {
        return Err(p.err("try sans except ni finally"));
    }
    Ok(Stmt::new(StmtKind::Try { body, err_var, handler, finally_ }, sp))
}
