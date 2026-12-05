//! juv_syntax — front-end du langage Juv.
//!
//! Pipeline : `source texte → tokens (avec INDENT/DEDENT) → AST`.
//! L'indentation est significative (famille Python).

pub mod ast;
pub mod lexer;
pub mod parser;
pub mod token;

pub use ast::*;
pub use lexer::lex;
pub use parser::parse;
pub use token::{Token, TokenKind};

/// Position dans le fichier source (ligne/colonne, 1-based).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Span {
    pub line: u32,
    pub col: u32,
}

impl Span {
    pub fn new(line: u32, col: u32) -> Self {
        Self { line, col }
    }
}

/// Erreur de syntaxe avec position.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SyntaxError {
    pub msg: String,
    pub span: Span,
}

impl std::fmt::Display for SyntaxError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}:{}: {}", self.span.line, self.span.col, self.msg)
    }
}

impl std::error::Error for SyntaxError {}

/// Parse un fichier complet, raccourci pratique.
pub fn parse_source(src: &str) -> Result<Module, SyntaxError> {
    let tokens = lex(src)?;
    parse(&tokens)
}
