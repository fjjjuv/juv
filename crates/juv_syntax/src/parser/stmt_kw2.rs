//! Secondary keywords: import/from, try, return.

use super::stmt::parse_body;
use super::Parser;
use crate::ast::{Stmt, StmtKind};
use crate::token::TokenKind;
use crate::SyntaxError;
pub(crate) use super::stmt_kw4::parse_foreign;

/// `import "lib.juv" [as name]` — loads and binds a module.
pub(crate) fn parse_import(p: &mut Parser) -> Result<StmtKind, SyntaxError> {
    p.bump(); // import
    let (path, implicit) = match p.bump() {
        TokenKind::Str(s) => (s, None),
        // `import modA` — raccourci : `modA.juv`, alias = `modA` (B24).
        TokenKind::Ident(n) => (format!("{n}.juv"), Some(n)),
        other => {
            return Err(p.err(&format!("expected \"..juv\" path, got {other:?}")))
        }
    };
    let alias = if p.eat(&TokenKind::As) {
        match p.bump() {
            TokenKind::Ident(n) => Some(n),
            other => return Err(p.err(&format!("expected alias, got {other:?}"))),
        }
    } else {
        implicit
    };
    Ok(StmtKind::Import { path, alias })
}

/// `from "lib.juv" import a, b` — binds module members.
pub(crate) fn parse_from(p: &mut Parser) -> Result<StmtKind, SyntaxError> {
    p.bump(); // from
    let path = match p.bump() {
        TokenKind::Str(s) => s,
        // `from modA import f` — même raccourci (B24).
        TokenKind::Ident(n) => format!("{n}.juv"),
        other => {
            return Err(p.err(&format!("expected \"..juv\" path, got {other:?}")))
        }
    };
    if !p.eat(&TokenKind::Import) {
        return Err(p.err("expected 'import' after from \"path\""));
    }
    let mut names = Vec::new();
    loop {
        match p.bump() {
            TokenKind::Ident(n) => names.push(n),
            other => {
                return Err(p.err(&format!("expected member, got {other:?}")))
            }
        }
        if !p.eat(&TokenKind::Comma) {
            break;
        }
    }
    Ok(StmtKind::FromImport { path, names })
}

/// `try: body except [T] [as e]: ... finally: always` — multiple
/// clauses; optional type; bare `except:` = catch-all.
pub(crate) fn parse_try(p: &mut Parser) -> Result<Stmt, SyntaxError> {
    use crate::ast::ExceptClause;
    use super::expr::parse_or_expr;
    let sp = p.span();
    p.bump(); // try
    let body = parse_body(p)?;
    let mut excepts = Vec::new();
    let mut finally_ = None;
    loop {
        p.skip_newlines();
        match p.peek() {
            TokenKind::Except => {
                p.bump();
                // `except T as e:` / `except T:` / `except e:` (catch-all
                // binding) / bare `except:`
                let ty = if matches!(
                    p.peek(),
                    TokenKind::Colon | TokenKind::Newline
                ) {
                    None
                } else {
                    Some(parse_or_expr(p)?)
                };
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
                excepts.push(ExceptClause { ty, name, body: parse_body(p)? });
            }
            TokenKind::Finally => {
                p.bump();
                finally_ = Some(parse_body(p)?);
                break;
            }
            _ => break,
        }
    }
    if excepts.is_empty() && finally_.is_none() {
        return Err(p.err("try without except or finally"));
    }
    Ok(Stmt::new(StmtKind::Try { body, excepts, finally_ }, sp))
}

/// Bare `return` → none; else value (tuple possible).
pub(crate) fn parse_return(
    p: &mut Parser,
    sp: crate::Span,
) -> Result<StmtKind, SyntaxError> {
    use crate::ast::{Expr, ExprKind};
    use super::expr::parse_expr_or_tuple;
    p.bump(); // return
    if matches!(
        p.peek(),
        TokenKind::Newline | TokenKind::Dedent | TokenKind::Eof
    ) {
        Ok(StmtKind::Return(Expr::new(ExprKind::NoneLit, sp)))
    } else {
        Ok(StmtKind::Return(parse_expr_or_tuple(p)?))
    }
}
