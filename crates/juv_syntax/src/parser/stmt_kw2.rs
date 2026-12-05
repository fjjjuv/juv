//! Keywords secondaires : import/from, try, return.

use super::stmt::parse_body;
use super::Parser;
use crate::ast::{Stmt, StmtKind};
use crate::token::TokenKind;
use crate::SyntaxError;

/// `import "lib.juv" [as nom]` — charge et lie un module.
pub(crate) fn parse_import(p: &mut Parser) -> Result<StmtKind, SyntaxError> {
    p.bump(); // import
    let path = match p.bump() {
        TokenKind::Str(s) => s,
        other => {
            return Err(p.err(&format!("chemin \"..juv\" attendu, trouvé {other:?}")))
        }
    };
    let alias = if p.eat(&TokenKind::As) {
        match p.bump() {
            TokenKind::Ident(n) => Some(n),
            other => return Err(p.err(&format!("alias attendu, trouvé {other:?}"))),
        }
    } else {
        None
    };
    Ok(StmtKind::Import { path, alias })
}

/// `from "lib.juv" import a, b` — lie des membres du module.
pub(crate) fn parse_from(p: &mut Parser) -> Result<StmtKind, SyntaxError> {
    p.bump(); // from
    let path = match p.bump() {
        TokenKind::Str(s) => s,
        other => {
            return Err(p.err(&format!("chemin \"..juv\" attendu, trouvé {other:?}")))
        }
    };
    if !p.eat(&TokenKind::Import) {
        return Err(p.err("'import' attendu après from \"chemin\""));
    }
    let mut names = Vec::new();
    loop {
        match p.bump() {
            TokenKind::Ident(n) => names.push(n),
            other => {
                return Err(p.err(&format!("membre attendu, trouvé {other:?}")))
            }
        }
        if !p.eat(&TokenKind::Comma) {
            break;
        }
    }
    Ok(StmtKind::FromImport { path, names })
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

/// `return` nu → none ; sinon valeur (tuple possible).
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
