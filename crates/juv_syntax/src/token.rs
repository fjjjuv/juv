//! Juv token definitions.

use crate::Span;

/// Kind of a lexical token.
#[derive(Debug, Clone, PartialEq)]
pub enum TokenKind {
    // Literals
    Int(i64),
    Float(f64),
    Str(String),
    /// f"..." — raw contents, interpolation resolved at parse
    FStr(String),
    Bool(bool),
    NoneLit,

    // Identifiers and keywords
    Ident(String),
    Def,
    If,
    Elif,
    Else,
    While,
    For,
    In,
    Return,
    Mut,
    Seq,
    And,
    Or,
    Not,
    Break,
    Continue,
    Assert,
    Is,
    Pass,
    Lambda,
    Try,
    Except,
    Finally,
    Raise,
    Yield,
    Import,
    From,
    As,
    Class,
    Match,
    Global,
    Nonlocal,
    With,
    Case,
    /// `foreign "lib": f(a) -> ty` — FFI declaration (B8)
    Foreign,

    // Line/block structure
    Newline,
    Indent,
    Dedent,

    // Punctuation
    Colon,     // :
    Comma,     // ,
    LParen,    // (
    RParen,    // )
    LBracket,  // [
    RBracket,  // ]
    LBrace,    // {
    RBrace,    // }
    Arrow,     // ->
    Question,  // ?
    Dot,       // .
    At,        // @ (decorators)

    // Operators
    Assign,    // =
    Plus, Minus, Star, Slash, Percent,
    Pow,       // **
    FloorDiv,  // //
    Eq,        // ==
    Ne,        // !=
    Lt, Gt, Le, Ge,
    // Compound assignments
    AddEq, SubEq, MulEq, DivEq, ModEq,  // += -= *= /= %=
    PowEq, FloorDivEq,                  // **= //=

    Eof,
}

/// A token with its source position.
#[derive(Debug, Clone, PartialEq)]
pub struct Token {
    pub kind: TokenKind,
    pub span: Span,
}

impl Token {
    pub fn new(kind: TokenKind, span: Span) -> Self {
        Self { kind, span }
    }
}
