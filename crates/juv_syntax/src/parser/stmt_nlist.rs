//! `global a, b` / `nonlocal a, b` — comma-separated name lists.

use super::Parser;
use crate::ast::StmtKind;
use crate::token::TokenKind;
use crate::SyntaxError;

fn parse_name_list(
    p: &mut Parser,
    kw: &str,
    mk: fn(Vec<String>) -> StmtKind,
) -> Result<StmtKind, SyntaxError> {
    p.bump();
    let mut names = Vec::new();
    loop {
        match p.bump() {
            TokenKind::Ident(n) => names.push(n),
            _ => return Err(p.err(&format!("expected identifier after {kw}"))),
        }
        if !p.eat(&TokenKind::Comma) {
            break;
        }
    }
    Ok(mk(names))
}

pub(crate) fn parse_global(p: &mut Parser) -> Result<StmtKind, SyntaxError> {
    parse_name_list(p, "global", StmtKind::Global)
}

pub(crate) fn parse_nonlocal(p: &mut Parser) -> Result<StmtKind, SyntaxError> {
    parse_name_list(p, "nonlocal", StmtKind::Nonlocal)
}
