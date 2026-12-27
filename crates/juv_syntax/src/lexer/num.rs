//! Littéraux numériques : `0x`/`0b`/`0o`, `1e-3`, `.5`, `5.`, `1_000`.

use super::Cursor;
use crate::token::TokenKind;
use crate::{Span, SyntaxError};

pub(super) fn number(cur: &mut Cursor, line: u32, col0: u32) -> Result<TokenKind, SyntaxError> {
    fn err(cur: &Cursor, line: u32, col0: u32, m: &str) -> SyntaxError {
        SyntaxError {
            msg: m.into(),
            span: Span::new(line, col0 + cur.col),
        }
    }
    // `0x`/`0b`/`0o` — littéraux hex/bin/oct (`_` tolérés).
    if cur.peek() == Some('0') {
        let radix = match cur.peek_second() {
            Some('x' | 'X') => Some(16),
            Some('b' | 'B') => Some(2),
            Some('o' | 'O') => Some(8),
            _ => None,
        };
        if let Some(r) = radix {
            cur.next();
            cur.next();
            let mut ds = String::new();
            while let Some(c) = cur.peek() {
                if c.is_digit(r) || c == '_' {
                    if c != '_' {
                        ds.push(c);
                    }
                    cur.next();
                } else {
                    break;
                }
            }
            if ds.is_empty() {
                return Err(err(cur, line, col0, "invalid integer literal"));
            }
            return i64::from_str_radix(&ds, r)
                .map(TokenKind::Int)
                .map_err(|_| err(cur, line, col0, "integer literal out of range"));
        }
    }
    let mut s = String::new();
    let mut is_float = false;
    while let Some(c) = cur.peek() {
        if c.is_ascii_digit() || c == '_' {
            cur.next();
            if c != '_' {
                s.push(c);
            }
        } else if c == '.'
            && cur.peek_second().is_some_and(|d| d.is_ascii_digit())
        {
            is_float = true;
            cur.next();
            s.push('.');
        } else if c == '.'
            && !s.is_empty()
            && !matches!(cur.peek_second(), Some(d) if d.is_alphabetic() || d == '_' || d == '.')
        {
            // `5.` — point terminal (pas devant `x.attr`/`..`).
            is_float = true;
            cur.next();
            s.push('.');
        } else if (c == 'e' || c == 'E')
            && !s.is_empty()
            && matches!(cur.peek_second(), Some(d) if d.is_ascii_digit() || d == '+' || d == '-')
        {
            // `1e18`, `2.5e-3`, `1E5` — notation scientifique.
            is_float = true;
            cur.next();
            s.push('e');
            if matches!(cur.peek(), Some('+' | '-')) {
                s.push(cur.next().unwrap());
            }
            if !cur.peek().is_some_and(|d| d.is_ascii_digit()) {
                return Err(err(cur, line, col0, "invalid exponent"));
            }
        } else {
            break;
        }
    }
    if is_float {
        s.parse().map(TokenKind::Float).map_err(|_| err(cur, line, col0, "invalid float"))
    } else {
        s.parse().map(TokenKind::Int).map_err(|_| err(cur, line, col0, "invalid integer"))
    }
}
