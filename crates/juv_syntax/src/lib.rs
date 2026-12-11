//! juv_syntax — Juv language front-end.
//!
//! Pipeline: `source text → tokens (with INDENT/DEDENT) → AST`.
//! Indentation is significant (Python family).

pub mod ast;
pub mod lexer;
pub mod parser;
pub mod token;

pub use ast::*;
pub use lexer::lex;
pub use parser::parse;
pub use token::{Token, TokenKind};

/// Position in the source file (line/column, 1-based).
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

/// Syntax error with position.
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

/// Parses a whole file, convenience shortcut.
pub fn parse_source(src: &str) -> Result<Module, SyntaxError> {
    let tokens = lex(src)?;
    parse(&tokens)
}
