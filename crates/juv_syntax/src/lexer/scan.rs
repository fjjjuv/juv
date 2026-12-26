//! Lexer core: logical lines then tokenization.
//!
//! Two passes: `logical_lines` joins lines split inside `()[]{}`
//! and strips comments (quote-aware); then each logical line yields
//! Indent/Dedent + tokens + Newline.

use super::line::lex_line;
use crate::token::{Token, TokenKind};
use crate::{Span, SyntaxError};

/// Lexes a whole source file into tokens.
pub fn lex(src: &str) -> Result<Vec<Token>, SyntaxError> {
    // A leading BOM (`\uFEFF`, default of Windows editors) is not
    // a source character — skip it instead of erroring.
    let src = src.trim_start_matches('\u{feff}');
    let mut tokens = Vec::new();
    let mut indents: Vec<u32> = vec![0];
    let mut last = 1u32;

    for (line_no, raw) in logical_lines(src) {
        last = line_no;
        let trimmed = raw.trim_end();
        let indent = (trimmed.len() - trimmed.trim_start().len()) as u32;
        emit_indent(&mut tokens, &mut indents, indent, line_no)?;
        lex_line(trimmed.trim_start(), line_no, indent + 1, &mut tokens)?;
        tokens.push(Token::new(TokenKind::Newline, Span::new(line_no, u32::MAX)));
    }

    while indents.len() > 1 {
        indents.pop();
        tokens.push(Token::new(TokenKind::Dedent, Span::new(last, 1)));
    }
    tokens.push(Token::new(TokenKind::Eof, Span::new(last, 1)));
    Ok(tokens)
}

/// Joins physical lines into logical lines:
/// - `#` cuts the comment, unless inside a string;
/// - if `()[]{}` remains open at end of line, the next line
///   continues the statement (multi-line calls/lists);
/// - empty/comment-only lines are skipped.
fn logical_lines(src: &str) -> Vec<(u32, String)> {
    let mut out = Vec::new();
    let mut buf = String::new();
    let mut depth = 0i32;
    let mut start_line = 1u32;

    for (i, raw) in src.lines().enumerate() {
        let no = (i + 1) as u32;
        let clean = strip_comment(raw);
        let d = bracket_delta(clean);
        if buf.is_empty() {
            if clean.trim().is_empty() {
                continue;
            }
            start_line = no;
        }
        if !buf.is_empty() {
            buf.push(' ');
        }
        buf.push_str(clean.trim_end());
        depth += d;
        if depth <= 0 && !buf.trim().is_empty() {
            out.push((start_line, std::mem::take(&mut buf)));
            depth = 0;
        }
    }
    if !buf.trim().is_empty() {
        out.push((start_line, buf));
    }
    out
}

/// Strips a `#...` comment, ignoring string contents.
fn strip_comment(line: &str) -> &str {
    let mut quote = None;
    let mut esc = false;
    for (i, c) in line.char_indices() {
        match (quote, esc, c) {
            (Some(_), true, _) => esc = false,
            (Some(_), false, '\\') => esc = true,
            (Some(q), false, c) if c == q => quote = None,
            (None, false, '"' | '\'') => quote = Some(c),
            (None, false, '#') => return &line[..i],
            _ => {}
        }
    }
    line
}

/// Balance of `( [ {` − `) ] }` outside strings.
fn bracket_delta(line: &str) -> i32 {
    let mut d = 0;
    let mut quote = None;
    let mut esc = false;
    for c in line.chars() {
        match (quote, esc, c) {
            (Some(_), true, _) => esc = false,
            (Some(_), false, '\\') => esc = true,
            (Some(q), false, c) if c == q => quote = None,
            (None, false, '"' | '\'') => quote = Some(c),
            (None, false, '(' | '[' | '{') => d += 1,
            (None, false, ')' | ']' | '}') => d -= 1,
            _ => {}
        }
    }
    d
}

/// Compares the current indentation to the stack and emits
/// Indent/Dedent.
fn emit_indent(
    tokens: &mut Vec<Token>,
    indents: &mut Vec<u32>,
    indent: u32,
    line: u32,
) -> Result<(), SyntaxError> {
    let top = *indents.last().unwrap();
    let sp = Span::new(line, 1);
    if indent > top {
        indents.push(indent);
        tokens.push(Token::new(TokenKind::Indent, sp));
    } else if indent < top {
        while *indents.last().unwrap() > indent {
            indents.pop();
            tokens.push(Token::new(TokenKind::Dedent, sp));
        }
        if *indents.last().unwrap() != indent {
            return Err(SyntaxError {
                msg: "inconsistent indentation".into(),
                span: sp,
            });
        }
    }
    Ok(())
}
