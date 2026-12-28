//! Lexing of identifiers, keywords and operators.

use super::Cursor;
use crate::token::TokenKind;
use crate::{Span, SyntaxError};

/// Identifier or keyword.
pub fn word(cur: &mut Cursor) -> TokenKind {
    let mut s = String::new();
    while let Some(c) = cur.peek() {
        if c.is_alphanumeric() || c == '_' {
            s.push(c);
            cur.next();
        } else {
            break;
        }
    }
    match s.as_str() {
        "def" => TokenKind::Def,
        "if" => TokenKind::If,
        "elif" => TokenKind::Elif,
        "else" => TokenKind::Else,
        "while" => TokenKind::While,
        "for" => TokenKind::For,
        "in" => TokenKind::In,
        "return" => TokenKind::Return,
        "mut" => TokenKind::Mut,
        "seq" => TokenKind::Seq,
        "and" => TokenKind::And,
        "or" => TokenKind::Or,
        "not" => TokenKind::Not,
        "break" => TokenKind::Break,
        "continue" => TokenKind::Continue,
        "assert" => TokenKind::Assert,
        "is" => TokenKind::Is,
        "pass" => TokenKind::Pass,
        "lambda" => TokenKind::Lambda,
        "try" => TokenKind::Try,
        "except" => TokenKind::Except,
        "finally" => TokenKind::Finally,
        "raise" => TokenKind::Raise,
        "yield" => TokenKind::Yield,
        "import" => TokenKind::Import,
        "from" => TokenKind::From,
        "as" => TokenKind::As,
        "class" => TokenKind::Class,
        "match" => TokenKind::Match,
        "case" => TokenKind::Case,
        "global" => TokenKind::Global,
        "nonlocal" => TokenKind::Nonlocal,
        "with" => TokenKind::With,
        "foreign" => TokenKind::Foreign,
        "true" => TokenKind::Bool(true),
        "false" => TokenKind::Bool(false),
        "none" => TokenKind::NoneLit,
        _ => TokenKind::Ident(s),
    }
}

/// Operator or punctuation: consumes 1 or 2 characters.
pub fn operator(cur: &mut Cursor, line: u32, col0: u32) -> Result<TokenKind, SyntaxError> {
    let c = cur.next().unwrap();
    // Two-character cases: look at the next char first.
    let kind = match c {
        '=' => maybe_two(cur, '=', TokenKind::Eq, TokenKind::Assign),
        '!' => match cur.peek() {
            Some('=') => {
                cur.next();
                TokenKind::Ne
            }
            _ => return Err(err("lone '!' not supported", line, col0 + cur.col)),
        },
        '<' => maybe_two(cur, '=', TokenKind::Le, TokenKind::Lt),
        '>' => maybe_two(cur, '=', TokenKind::Ge, TokenKind::Gt),
        '-' => match cur.peek() {
            Some('>') => {
                cur.next();
                TokenKind::Arrow
            }
            Some('=') => {
                cur.next();
                TokenKind::SubEq
            }
            _ => TokenKind::Minus,
        },
        '+' => maybe_two(cur, '=', TokenKind::AddEq, TokenKind::Plus),
        '*' => match cur.peek() {
            Some('*') => {
                cur.next();
                maybe_two(cur, '=', TokenKind::PowEq, TokenKind::Pow)
            }
            Some('=') => {
                cur.next();
                TokenKind::MulEq
            }
            _ => TokenKind::Star,
        },
        '/' => match cur.peek() {
            Some('/') => {
                cur.next();
                maybe_two(cur, '=', TokenKind::FloorDivEq, TokenKind::FloorDiv)
            }
            Some('=') => {
                cur.next();
                TokenKind::DivEq
            }
            _ => TokenKind::Slash,
        },
        '%' => maybe_two(cur, '=', TokenKind::ModEq, TokenKind::Percent),
        ':' => TokenKind::Colon,
        ',' => TokenKind::Comma,
        '(' => TokenKind::LParen,
        ')' => TokenKind::RParen,
        '[' => TokenKind::LBracket,
        ']' => TokenKind::RBracket,
        '{' => TokenKind::LBrace,
        '}' => TokenKind::RBrace,
        '?' => TokenKind::Question,
        '.' => TokenKind::Dot,
        '@' => TokenKind::At,
        other => {
            // N49 — caractères de contrôle échappés (sinon `\f`
            // est invisible dans le message d'erreur).
            let d = match other {
                c if c.is_control() => format!("\\x{:02x}", c as u32),
                c => c.to_string(),
            };
            return Err(err(&format!("unexpected character '{d}'"), line, col0 + cur.col))
        }
    };
    Ok(kind)
}

/// If the next char is `want`, consumes it and returns `two`,
/// else `one`.
fn maybe_two(cur: &mut Cursor, want: char, two: TokenKind, one: TokenKind) -> TokenKind {
    if cur.eat(want) {
        two
    } else {
        one
    }
}

fn err(msg: &str, line: u32, col: u32) -> SyntaxError {
    SyntaxError { msg: msg.into(), span: Span::new(line, col) }
}
