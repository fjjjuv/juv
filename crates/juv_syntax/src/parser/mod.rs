//! Juv parser: tokens → AST. Recursive descent, handles
//! INDENT/DEDENT.

mod atom;
mod expr;
mod fstr;
mod lit;
mod stmt;
mod stmt_assign;
mod stmt_kw;
mod stmt_kw2;
mod stmt_kw3;
mod stmt_kw4;
mod stmt_nlist;

use crate::token::{Token, TokenKind};
use crate::{Module, Span, SyntaxError};

/// Entry point: parses all tokens into a Module.
pub fn parse(tokens: &[Token]) -> Result<Module, SyntaxError> {
    let mut p = Parser { toks: tokens, pos: 0 };
    let stmts = stmt::parse_block(&mut p, 0)?;
    p.expect(&TokenKind::Eof)?;
    Ok(Module { stmts })
}

/// Parses a single expression (used for f-string interpolation).
pub fn parse_inline_expr(src: &str) -> Result<crate::ast::Expr, SyntaxError> {
    parse_inline_expr_at(src, 1, 1)
}

/// Idem mais l'expression est placée à `line0:col0` — on décale
/// `line`/`col` de chaque token APRÈS le lex (pas de padding :
/// newline → Indent, espaces en tête → Indent). N33 : erreurs
/// localisées au site réel, plus d'effondrement `1:1`.
pub fn parse_inline_expr_at(
    src: &str,
    line0: u32,
    col0: u32,
) -> Result<crate::ast::Expr, SyntaxError> {
    let mut toks = crate::lex(&format!("{src}\n"))?;
    toks.iter_mut().for_each(|t| {
        t.span.line = t.span.line.saturating_add(line0 - 1);
        t.span.col = t.span.col.saturating_add(col0 - 1);
    });
    let mut p = Parser { toks: &toks, pos: 0 };
    let e = expr::parse_expr(&mut p)?;
    p.eat(&TokenKind::Newline);
    p.expect(&TokenKind::Eof)?;
    Ok(e)
}

/// Parser state: token stream + position.
pub struct Parser<'a> {
    pub toks: &'a [Token],
    pub pos: usize,
}

impl<'a> Parser<'a> {
    /// Current token (Eof at end).
    pub fn peek(&self) -> &TokenKind {
        &self.toks.get(self.pos).map(|t| &t.kind).unwrap_or(&TokenKind::Eof)
    }

    /// Token at +n positions.
    pub fn peek_n(&self, n: usize) -> &TokenKind {
        &self.toks.get(self.pos + n).map(|t| &t.kind).unwrap_or(&TokenKind::Eof)
    }

    /// Consumes the current token (clone of its kind) and advances.
    pub fn bump(&mut self) -> TokenKind {
        let t = self.peek().clone();
        if self.pos < self.toks.len() {
            self.pos += 1;
        }
        t
    }

    /// Span of the current token.
    pub fn span(&self) -> Span {
        self.toks.get(self.pos).map(|t| t.span).unwrap_or_default()
    }

    /// Consumes a specific token, error otherwise.
    pub fn expect(&mut self, kind: &TokenKind) -> Result<(), SyntaxError> {
        if std::mem::discriminant(self.peek()) == std::mem::discriminant(kind) {
            self.bump();
            Ok(())
        } else {
            Err(self.err(&format!("expected {kind:?}, got {:?}", self.peek())))
        }
    }

    /// Consumes if present, returns bool.
    pub fn eat(&mut self, kind: &TokenKind) -> bool {
        if std::mem::discriminant(self.peek()) == std::mem::discriminant(kind) {
            self.bump();
            true
        } else {
            false
        }
    }

    /// Error at the current position.
    pub fn err(&self, msg: &str) -> SyntaxError {
        SyntaxError { msg: msg.into(), span: self.span() }
    }

    /// Skips Newlines (between blocks, empty logical lines).
    pub fn skip_newlines(&mut self) {
        while matches!(self.peek(), TokenKind::Newline) {
            self.pos += 1;
        }
    }
}
