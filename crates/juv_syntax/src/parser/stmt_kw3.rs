//! Keywords structurels : class, match, décorateurs.

use super::expr::{parse_expr, parse_or_expr};
use super::stmt::parse_body;
use super::Parser;
use crate::ast::{Stmt, StmtKind};
use crate::token::TokenKind;
use crate::SyntaxError;

/// `class Nom(Base):` — héritage simple (expr : valeur classe).
pub(crate) fn parse_class(p: &mut Parser) -> Result<StmtKind, SyntaxError> {
    p.bump(); // class
    let name = match p.bump() {
        TokenKind::Ident(n) => n,
        other => {
            return Err(p.err(&format!("nom de classe attendu, trouvé {other:?}")))
        }
    };
    let base = if p.eat(&TokenKind::LParen) {
        let b = parse_expr(p)?;
        p.expect(&TokenKind::RParen)?;
        Some(b)
    } else {
        None
    };
    Ok(StmtKind::Class {
        name,
        base,
        decorators: Vec::new(),
        body: parse_body(p)?,
    })
}

/// `match e:` + `case pat [if g]:` blocs — pattern = expression :
/// `_` joker, `x` capture, `[p, ..]` déstructuration, littéral = égale.
pub(crate) fn parse_match(p: &mut Parser) -> Result<Stmt, SyntaxError> {
    let sp = p.span();
    p.bump(); // match
    let subject = parse_expr(p)?;
    p.expect(&TokenKind::Colon)?;
    p.expect(&TokenKind::Newline)?;
    p.expect(&TokenKind::Indent)?;
    let mut arms = Vec::new();
    loop {
        p.skip_newlines();
        if !matches!(p.peek(), TokenKind::Case) {
            break;
        }
        p.bump(); // case
        // Alternatives `case 1, 2:` — un bras par pattern (partagent
        // garde et corps). `[a, b]` reste un pattern liste.
        let mut pats = vec![parse_or_expr(p)?];
        while p.eat(&TokenKind::Comma) {
            if matches!(
                p.peek(),
                TokenKind::Colon | TokenKind::If | TokenKind::Newline
            ) {
                break;
            }
            pats.push(parse_or_expr(p)?);
        }
        // `case pat if g:` — garde optionnelle (Python 3.10)
        let guard = if p.eat(&TokenKind::If) {
            Some(parse_expr(p)?)
        } else {
            None
        };
        let body = parse_body(p)?;
        for pat in pats {
            arms.push((pat, guard.clone(), body.clone()));
        }
    }
    p.eat(&TokenKind::Dedent);
    if arms.is_empty() {
        return Err(p.err("match sans case"));
    }
    Ok(Stmt::new(StmtKind::Match { subject, arms }, sp))
}

/// `with expr [as name]:` — protocole enter()/exit(err) sur l'objet.
pub(crate) fn parse_with(p: &mut Parser) -> Result<Stmt, SyntaxError> {
    let sp = p.span();
    p.bump(); // with
    let expr = parse_expr(p)?;
    let name = if p.eat(&TokenKind::As) {
        match p.bump() {
            TokenKind::Ident(n) => Some(n),
            other => {
                return Err(p.err(&format!(
                    "nom attendu après as, trouvé {other:?}"
                )))
            }
        }
    } else {
        None
    };
    Ok(Stmt::new(StmtKind::With { expr, name, body: parse_body(p)? }, sp))
}

/// `@d1 @d2` + `def`/`class` — décorateurs, proche d'abord.
pub(crate) fn parse_decorated(p: &mut Parser) -> Result<StmtKind, SyntaxError> {
    let mut decs = Vec::new();
    while matches!(p.peek(), TokenKind::At) {
        p.bump();
        decs.push(parse_expr(p)?);
        if !matches!(p.peek(), TokenKind::Newline) {
            return Err(p.err("décorateur seul sur sa ligne"));
        }
        p.skip_newlines();
    }
    let mut kind = match p.peek() {
        TokenKind::Def => super::stmt_kw::parse_def(p)?,
        TokenKind::Class => parse_class(p)?,
        _ => return Err(p.err("décorateur sans def/class")),
    };
    match &mut kind {
        StmtKind::FnDef { decorators, .. } => *decorators = decs,
        StmtKind::Class { decorators, .. } => *decorators = decs,
        _ => unreachable!(),
    }
    Ok(kind)
}
