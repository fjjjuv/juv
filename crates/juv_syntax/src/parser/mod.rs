//! Parser Juv : tokens → AST. Descente récursive, gère INDENT/DEDENT.

mod atom;
mod expr;
mod fstr;
mod lit;
mod stmt;
mod stmt_assign;
mod stmt_kw;
mod stmt_kw2;
mod stmt_kw3;

use crate::token::{Token, TokenKind};
use crate::{Module, Span, SyntaxError};

/// Point d'entrée : parse tous les tokens en un Module.
pub fn parse(tokens: &[Token]) -> Result<Module, SyntaxError> {
    let mut p = Parser { toks: tokens, pos: 0 };
    let stmts = stmt::parse_block(&mut p, 0)?;
    p.expect(&TokenKind::Eof)?;
    Ok(Module { stmts })
}

/// Parse une expression isolée (utilisé pour l'interpolation f-string).
pub fn parse_inline_expr(src: &str) -> Result<crate::ast::Expr, SyntaxError> {
    let toks = crate::lex(&format!("{src}\n"))?;
    let mut p = Parser { toks: &toks, pos: 0 };
    let e = expr::parse_expr(&mut p)?;
    p.eat(&TokenKind::Newline);
    p.expect(&TokenKind::Eof)?;
    Ok(e)
}

/// État du parseur : flux de tokens + position.
pub struct Parser<'a> {
    pub toks: &'a [Token],
    pub pos: usize,
}

impl<'a> Parser<'a> {
    /// Token courant (Eof si fin).
    pub fn peek(&self) -> &TokenKind {
        &self.toks.get(self.pos).map(|t| &t.kind).unwrap_or(&TokenKind::Eof)
    }

    /// Token à +n positions.
    pub fn peek_n(&self, n: usize) -> &TokenKind {
        &self.toks.get(self.pos + n).map(|t| &t.kind).unwrap_or(&TokenKind::Eof)
    }

    /// Consomme le token courant (clone de son kind) et avance.
    pub fn bump(&mut self) -> TokenKind {
        let t = self.peek().clone();
        if self.pos < self.toks.len() {
            self.pos += 1;
        }
        t
    }

    /// Span du token courant.
    pub fn span(&self) -> Span {
        self.toks.get(self.pos).map(|t| t.span).unwrap_or_default()
    }

    /// Consomme un token précis, erreur sinon.
    pub fn expect(&mut self, kind: &TokenKind) -> Result<(), SyntaxError> {
        if std::mem::discriminant(self.peek()) == std::mem::discriminant(kind) {
            self.bump();
            Ok(())
        } else {
            Err(self.err(&format!("attendu {kind:?}, trouvé {:?}", self.peek())))
        }
    }

    /// Consomme si présent, retourne bool.
    pub fn eat(&mut self, kind: &TokenKind) -> bool {
        if std::mem::discriminant(self.peek()) == std::mem::discriminant(kind) {
            self.bump();
            true
        } else {
            false
        }
    }

    /// Erreur à la position courante.
    pub fn err(&self, msg: &str) -> SyntaxError {
        SyntaxError { msg: msg.into(), span: self.span() }
    }

    /// Saute les Newline (entre blocs, lignes vides logiques).
    pub fn skip_newlines(&mut self) {
        while matches!(self.peek(), TokenKind::Newline) {
            self.pos += 1;
        }
    }
}
