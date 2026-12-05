//! Parsing des statements : dispatch par mot-clé + expressions.
//! Les blocs reposent sur INDENT/DEDENT.

use super::expr::{parse_expr, parse_expr_or_tuple};
use super::stmt_assign::{parse_assign, parse_expr_stmt};
use super::stmt_kw::*;
use super::stmt_kw2::*;
use super::stmt_kw3::*;
use super::Parser;
use crate::ast::{Stmt, StmtKind};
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
    let kind = match p.peek() {
        TokenKind::Def => parse_def(p)?,
        TokenKind::Return => parse_return(p, sp)?,
        TokenKind::Try => return parse_try(p),
        TokenKind::Raise => {
            p.bump();
            StmtKind::Raise(parse_expr(p)?)
        }
        TokenKind::Yield => {
            p.bump();
            StmtKind::Yield(parse_expr_or_tuple(p)?)
        }
        TokenKind::Import => parse_import(p)?,
        TokenKind::From => parse_from(p)?,
        TokenKind::Foreign => parse_foreign(p)?,
        TokenKind::Class => parse_class(p)?,
        TokenKind::At => parse_decorated(p)?,
        TokenKind::Match => return parse_match(p),
        TokenKind::With => return parse_with(p),
        TokenKind::Global => {
            p.bump();
            let mut names = Vec::new();
            loop {
                match p.bump() {
                    TokenKind::Ident(n) => names.push(n),
                    _ => return Err(p.err("identifiant attendu après global")),
                }
                if !p.eat(&TokenKind::Comma) {
                    break;
                }
            }
            StmtKind::Global(names)
        }
        TokenKind::If => return parse_if(p),
        TokenKind::While => return parse_while(p),
        TokenKind::For => return parse_for(p),
        TokenKind::Seq => {
            p.bump();
            StmtKind::Seq { body: parse_body(p)? }
        }
        TokenKind::Assert => {
            p.bump();
            let cond = parse_expr(p)?;
            let msg = if p.eat(&TokenKind::Comma) {
                Some(parse_expr(p)?)
            } else {
                None
            };
            StmtKind::Assert { cond, msg }
        }
        TokenKind::Break => {
            p.bump();
            StmtKind::Break
        }
        TokenKind::Pass => {
            p.bump();
            StmtKind::Pass
        }
        TokenKind::Continue => {
            p.bump();
            StmtKind::Continue
        }
        TokenKind::Mut => {
            p.bump();
            parse_assign(p, true)?
        }
        // M6 — blocs contextuels `requires:`/`ensures:`/`state:` :
        // ident + ':' (prioritaire sur l'annotation `x: ty` — un
        // paramètre/portée ne peut pas s'appeler ainsi annoté).
        TokenKind::Ident(n)
            if matches!(n.as_str(), "requires" | "ensures" | "state")
                && matches!(p.peek_n(1), TokenKind::Colon) =>
        {
            let n = n.clone();
            p.bump();
            let body = parse_body(p)?;
            match n.as_str() {
                "requires" => StmtKind::Requires { body },
                "ensures" => StmtKind::Ensures { body },
                _ => StmtKind::State { body },
            }
        }
        TokenKind::Ident(_)
            if matches!(p.peek_n(1), TokenKind::Assign | TokenKind::Colon) =>
        {
            parse_assign(p, false)?
        }
        TokenKind::Ident(_) if matches!(p.peek_n(1), TokenKind::Comma) => {
            // `a, b = v` — dépaquetage (swap : `a, b = b, a`)
            let name = match p.bump() {
                TokenKind::Ident(n) => n,
                _ => unreachable!(),
            };
            let mut names = vec![name];
            while p.eat(&TokenKind::Comma) {
                match p.bump() {
                    TokenKind::Ident(n) => names.push(n),
                    _ => return Err(p.err("identifiant attendu")),
                }
            }
            p.expect(&TokenKind::Assign)?;
            // `a, b = b, a` — le RHS est un tuple (sucre liste)
            StmtKind::Unpack { names, value: parse_expr_or_tuple(p)? }
        }
        _ => parse_expr_stmt(p, sp)?,
    };
    Ok(Stmt::new(kind, sp))
}