//! Parsing des statements : def, if/elif/else, while, for, seq,
//! return, assign, expression. Les blocs reposent sur INDENT/DEDENT.

use super::expr::parse_expr;
use super::Parser;
use crate::ast::{ExprKind, Stmt, StmtKind};
use crate::token::TokenKind;
use crate::SyntaxError;

/// Parse un bloc : soit des statements jusqu'à `stop` (niveau module,
/// stop = Eof), soit un bloc `:` + INDENT ... DEDENT.
/// `depth == 0` → module ; `> 0` → attend un bloc indenté.
pub fn parse_block(p: &mut Parser, depth: u32) -> Result<Vec<Stmt>, SyntaxError> {
    let mut stmts = Vec::new();
    loop {
        p.skip_newlines();
        match p.peek() {
            TokenKind::Eof | TokenKind::Dedent if depth == 0 => {
                p.eat(&TokenKind::Dedent);
                break;
            }
            TokenKind::Dedent | TokenKind::Eof if depth > 0 => {
                p.eat(&TokenKind::Dedent);
                break;
            }
            _ => stmts.push(parse_stmt(p)?),
        }
    }
    Ok(stmts)
}

/// Après `:` : statement inline OU bloc indenté.
fn parse_body(p: &mut Parser) -> Result<Vec<Stmt>, SyntaxError> {
    p.expect(&TokenKind::Colon)?;
    if p.eat(&TokenKind::Newline) {
        p.expect(&TokenKind::Indent)?;
        parse_block(p, 1)
    } else {
        Ok(vec![parse_stmt(p)?])
    }
}

fn parse_stmt(p: &mut Parser) -> Result<Stmt, SyntaxError> {
    let sp = p.span();
    let kind = match p.peek() {
        TokenKind::Def => parse_def(p)?,
        TokenKind::Return => {
            p.bump();
            StmtKind::Return(parse_expr(p)?)
        }
        TokenKind::If => return parse_if(p),
        TokenKind::While => return parse_while(p),
        TokenKind::For => return parse_for(p),
        TokenKind::Seq => {
            p.bump();
            StmtKind::Seq { body: parse_body(p)? }
        }
        TokenKind::Mut => {
            p.bump();
            parse_assign(p, true)?
        }
        TokenKind::Ident(_)
            if matches!(p.peek_n(1), TokenKind::Assign | TokenKind::Colon) =>
        {
            parse_assign(p, false)?
        }
        _ => {
            let e = parse_expr(p)?;
            if p.eat(&TokenKind::Assign) {
                // Cible : index `l[i] = v` (Ident déjà traité plus haut)
                match e.kind {
                    ExprKind::Index { obj, index } => {
                        let value = parse_expr(p)?;
                        StmtKind::IndexAssign {
                            target: *obj,
                            index: *index,
                            value,
                        }
                    }
                    _ => return Err(p.err("cible d'assignation invalide")),
                }
            } else {
                StmtKind::Expr(e)
            }
        }
    };
    Ok(Stmt::new(kind, sp))
}

fn parse_def(p: &mut Parser) -> Result<StmtKind, SyntaxError> {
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

fn parse_assign(p: &mut Parser, mutable: bool) -> Result<StmtKind, SyntaxError> {
    let name = match p.bump() {
        TokenKind::Ident(n) => n,
        _ => return Err(p.err("identifiant attendu")),
    };
    if p.eat(&TokenKind::Colon) {
        parse_expr(p)?; // annotation de type : lue, ignorée pour l'instant
    }
    p.expect(&TokenKind::Assign)?;
    Ok(StmtKind::Assign { name, mutable, value: parse_expr(p)? })
}

fn parse_if(p: &mut Parser) -> Result<Stmt, SyntaxError> {
    let sp = p.span();
    p.bump(); // if
    let cond = parse_expr(p)?;
    let mut arms = vec![(cond, parse_body(p)?)];
    let mut else_ = None;
    loop {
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

fn parse_while(p: &mut Parser) -> Result<Stmt, SyntaxError> {
    let sp = p.span();
    p.bump();
    let cond = parse_expr(p)?;
    Ok(Stmt::new(StmtKind::While { cond, body: parse_body(p)? }, sp))
}

fn parse_for(p: &mut Parser) -> Result<Stmt, SyntaxError> {
    let sp = p.span();
    p.bump();
    let var = match p.bump() {
        TokenKind::Ident(n) => n,
        _ => return Err(p.err("variable de boucle attendue")),
    };
    p.expect(&TokenKind::In)?;
    let iter = parse_expr(p)?;
    Ok(Stmt::new(StmtKind::For { var, iter, body: parse_body(p)? }, sp))
}
