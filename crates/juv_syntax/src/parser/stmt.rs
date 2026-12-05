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
pub(crate) fn parse_body(p: &mut Parser) -> Result<Vec<Stmt>, SyntaxError> {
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
    use super::stmt_kw::*;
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
        TokenKind::Break => {
            p.bump();
            StmtKind::Break
        }
        TokenKind::Continue => {
            p.bump();
            StmtKind::Continue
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