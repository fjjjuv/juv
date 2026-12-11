//! Tokenization of one logical line: numbers, strings (incl.
//! f-strings), identifiers, operators.

use super::words::{operator, word};
use super::Cursor;
use crate::token::{Token, TokenKind};
use crate::{Span, SyntaxError};

/// Lexes the contents of a line (excluding indentation).
pub(crate) fn lex_line(
    line: &str,
    line_no: u32,
    col0: u32,
    out: &mut Vec<Token>,
) -> Result<(), SyntaxError> {
    let mut cur = Cursor::new(line);
    while let Some(c) = cur.peek() {
        let sp = Span::new(line_no, col0 + cur.col.saturating_sub(1));
        match c {
            ' ' | '\t' | '\r' => {
                cur.next();
            }
            '0'..='9' => out.push(Token::new(number(&mut cur, line_no, col0)?, sp)),
            '"' | '\'' => {
                out.push(Token::new(string(&mut cur, c, false, line_no, col0)?, sp))
            }
            'f' if matches!(cur.peek_second(), Some('"' | '\'')) => {
                let q = {
                    cur.next(); // 'f'
                    cur.peek().unwrap()
                };
                out.push(Token::new(string(&mut cur, q, true, line_no, col0)?, sp))
            }
            c if c.is_alphabetic() || c == '_' => out.push(Token::new(word(&mut cur), sp)),
            _ => out.push(Token::new(operator(&mut cur, line_no, col0)?, sp)),
        }
    }
    Ok(())
}

fn number(cur: &mut Cursor, line: u32, col0: u32) -> Result<TokenKind, SyntaxError> {
    let mut s = String::new();
    let mut is_float = false;
    while let Some(c) = cur.peek() {
        if c.is_ascii_digit() || c == '_' {
            cur.next();
            if c != '_' {
                s.push(c);
            }
        } else if c == '.' && cur.peek_second().is_some_and(|d| d.is_ascii_digit()) {
            is_float = true;
            cur.next();
            s.push('.');
        } else {
            break;
        }
    }
    let err = |m: &str| SyntaxError {
        msg: m.into(),
        span: Span::new(line, col0 + cur.col),
    };
    if is_float {
        s.parse().map(TokenKind::Float).map_err(|_| err("invalid float"))
    } else {
        s.parse().map(TokenKind::Int).map_err(|_| err("invalid integer"))
    }
}

/// `'`/`"` string; if `fstring`, produces `TokenKind::FStr`.
fn string(
    cur: &mut Cursor,
    q: char,
    fstring: bool,
    line: u32,
    col0: u32,
) -> Result<TokenKind, SyntaxError> {
    cur.next(); // opening quote
    let mut s = String::new();
    loop {
        match cur.next() {
            Some(c) if c == q => {
                return Ok(if fstring { TokenKind::FStr(s) } else { TokenKind::Str(s) })
            }
            Some('\\') => match cur.next() {
                Some('n') => s.push('\n'),
                Some('t') => s.push('\t'),
                Some(c) => s.push(c),
                None => break,
            },
            Some(c) => s.push(c),
            None => break,
        }
    }
    Err(SyntaxError {
        msg: "unterminated string".into(),
        span: Span::new(line, col0 + cur.col),
    })
}
