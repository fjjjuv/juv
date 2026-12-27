//! FFI keyword: `foreign "lib": f(a, b) -> ty` declarations —
//! split from `stmt_kw2.rs` (150-line cap).

use super::Parser;
use crate::ast::{Stmt, StmtKind};
use crate::token::TokenKind;
use crate::SyntaxError;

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

/// `del x` / `del d[k]` — unbinds a name or removes a container
/// slot; comma-separated targets (name or `obj[i]` only).
pub(crate) fn parse_del(p: &mut Parser) -> Result<StmtKind, SyntaxError> {
    p.bump(); // del
    let mut targets = Vec::new();
    loop {
        let e = super::expr::parse_expr(p)?;
        match e.kind {
            crate::ast::ExprKind::Ident(_) | crate::ast::ExprKind::Index { .. } => {}
            _ => {
                return Err(p.err(
                    "del: expected a name or a container index (del x, del d[k])",
                ))
            }
        }
        targets.push(e);
        if !p.eat(&TokenKind::Comma) {
            break;
        }
    }
    Ok(StmtKind::Del { targets })
}
