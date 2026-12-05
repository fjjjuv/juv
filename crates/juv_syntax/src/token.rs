//! Définition des tokens Juv.

use crate::Span;

/// Type d'un token lexical.
#[derive(Debug, Clone, PartialEq)]
pub enum TokenKind {
    // Littéraux
    Int(i64),
    Float(f64),
    Str(String),
    /// f"..." — le contenu brut, interpolation résolue au parse
    FStr(String),
    Bool(bool),
    NoneLit,

    // Identifiants et mots-clés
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
    With,
    Case,
    /// `foreign "lib": f(a) -> ty` — déclaration FFI (B8)
    Foreign,

    // Structure de ligne / blocs
    Newline,
    Indent,
    Dedent,

    // Ponctuation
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
    At,        // @ (décorateurs)

    // Opérateurs
    Assign,    // =
    Plus, Minus, Star, Slash, Percent,
    Pow,       // **
    FloorDiv,  // //
    Eq,        // ==
    Ne,        // !=
    Lt, Gt, Le, Ge,
    // Assignations composées
    AddEq, SubEq, MulEq, DivEq, ModEq,  // += -= *= /= %=
    PowEq, FloorDivEq,                  // **= //=

    Eof,
}

/// Un token avec sa position source.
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
