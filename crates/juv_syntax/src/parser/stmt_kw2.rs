//! Secondary keywords: import/from, try, return.

use super::stmt::parse_body;
use super::Parser;
use crate::ast::{Stmt, StmtKind};
use crate::token::TokenKind;
use crate::SyntaxError;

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

/// `foreign "lib": f(a, b) -> int` — declares a native symbol (FFI
/// B8). One declaration per line: no body, `-> ty` optional
/// (default `none`). Only arity matters — arg types are marshalled
/// at call time from the value's runtime kind.
pub(crate) fn parse_foreign(p: &mut Parser) -> Result<StmtKind, SyntaxError> {
    p.bump(); // foreign
    let lib = match p.bump() {
        TokenKind::Str(s) => s,
        other => {
            return Err(p.err(&format!("expected \"..dll\" library, got {other:?}")))
        }
    };
    p.expect(&TokenKind::Colon)?;
    // B8 cont. — multi-declaration block: `foreign "lib":` followed
    // by an indented block of `f(a, b) -> ty` declarations.
    if p.eat(&TokenKind::Newline) {
        p.expect(&TokenKind::Indent)?;
        let mut body = Vec::new();
        loop {
            p.skip_newlines();
            if matches!(p.peek(), TokenKind::Dedent | TokenKind::Eof) {
                p.eat(&TokenKind::Dedent);
                break;
            }
            let sp = p.span();
            body.push(Stmt::new(foreign_decl(p, &lib)?, sp));
        }
        return Ok(StmtKind::Seq { body });
    }
    foreign_decl(p, &lib)
}

/// `f(a, b) -> ty` — one symbol declaration in `lib`;
/// `struct Name(f: ty, …)` — a struct layout (pointer FFI).
fn foreign_decl(
    p: &mut Parser,
    lib: &str,
) -> Result<StmtKind, SyntaxError> {
    let lib = lib.to_string();
    let name = match p.bump() {
        TokenKind::Ident(n) => n,
        other => {
            return Err(p.err(&format!("expected symbol, got {other:?}")))
        }
    };
    // `struct Point(x: int, y: float)` — `struct` = contextual ident.
    if name == "struct" {
        let name = match p.bump() {
            TokenKind::Ident(n) => n,
            other => {
                return Err(p.err(&format!(
                    "expected struct name, got {other:?}"
                )))
            }
        };
        p.expect(&TokenKind::LParen)?;
        let mut fields = Vec::new();
        if !matches!(p.peek(), TokenKind::RParen) {
            loop {
                let f = match p.bump() {
                    TokenKind::Ident(n) => n,
                    other => {
                        return Err(p.err(&format!(
                            "expected field, got {other:?}"
                        )))
                    }
                };
                p.expect(&TokenKind::Colon)?;
                let t = match p.bump() {
                    TokenKind::Ident(n) => n,
                    other => {
                        return Err(p.err(&format!(
                            "expected type, got {other:?}"
                        )))
                    }
                };
                fields.push((f, t));
                if !p.eat(&TokenKind::Comma) {
                    break;
                }
            }
        }
        p.expect(&TokenKind::RParen)?;
        return Ok(StmtKind::ForeignStruct { lib, name, fields });
    }
    p.expect(&TokenKind::LParen)?;
    let mut params = Vec::new();
    if !matches!(p.peek(), TokenKind::RParen) {
        loop {
            match p.bump() {
                TokenKind::Ident(n) => params.push(n),
                other => {
                    return Err(p.err(&format!("expected parameter, got {other:?}")))
                }
            }
            if !p.eat(&TokenKind::Comma) {
                break;
            }
        }
    }
    p.expect(&TokenKind::RParen)?;
    let ret = if p.eat(&TokenKind::Arrow) {
        match p.bump() {
            TokenKind::Ident(n) => Some(n),
            TokenKind::NoneLit => Some("none".into()),
            other => {
                return Err(p.err(&format!("expected return type, got {other:?}")))
            }
        }
    } else {
        None
    };
    Ok(StmtKind::Foreign { lib, name, params, ret })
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
