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
            '0'..='9' => out.push(Token::new(super::num::number(&mut cur, line_no, col0)?, sp)),
            // `.5` — float commençant par le point.
            '.' if cur.peek_second().is_some_and(|d| d.is_ascii_digit()) => {
                out.push(Token::new(super::num::number(&mut cur, line_no, col0)?, sp))
            }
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
                Some('r') => s.push('\r'),
                Some('0') => s.push('\0'),
                // `\xNN` — échappement hex (2 chiffres requis).
                Some('x') => {
                    let h: String =
                        (0..2).filter_map(|_| cur.next()).collect();
                    match u32::from_str_radix(&h, 16)
                        .ok()
                        .filter(|_| h.len() == 2)
                        .and_then(char::from_u32)
                    {
                        Some(c) => s.push(c),
                        None => {
                            return Err(SyntaxError {
                                msg: "invalid \\xNN escape".into(),
                                span: Span::new(line, col0 + cur.col),
                            })
                        }
                    }
                }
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
