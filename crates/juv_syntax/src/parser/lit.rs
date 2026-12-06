//! Littéraux composites : listes `[...]`, dicts `{k: v}` et leurs
//! compréhensions `[e for vars in it if c]` / `{k: v for vars in it}`.

use super::expr::{parse_expr, parse_or_expr};
use super::Parser;
use crate::ast::{Expr, ExprKind};
use crate::token::TokenKind;
use crate::{Span, SyntaxError};

/// `[e, ...]` ou `[e for vars in it if c]`.
pub fn parse_list(p: &mut Parser, sp: Span) -> Result<Expr, SyntaxError> {
    if matches!(p.peek(), TokenKind::RBracket) {
        p.bump();
        return Ok(Expr::new(ExprKind::List(Vec::new()), sp));
    }
    let first = lit_item(p)?;
    if matches!(p.peek(), TokenKind::For) {
        let (vars, iter, cond) = parse_comp_tail(p)?;
        p.expect(&TokenKind::RBracket)?;
        return Ok(Expr::new(
            ExprKind::ListComp {
                expr: Box::new(first),
                vars,
                iter: Box::new(iter),
                cond: cond.map(Box::new),
            },
            sp,
        ));
    }
    let mut items = vec![first];
    while p.eat(&TokenKind::Comma) && !matches!(p.peek(), TokenKind::RBracket) {
        items.push(lit_item(p)?);
    }
    p.expect(&TokenKind::RBracket)?;
    Ok(Expr::new(ExprKind::List(items), sp))
}

/// Un élément de liste littérale : `*e` (éclaté — splice à l'éval,
/// `*rest` en pattern de match) ou `e` positionnel.
fn lit_item(p: &mut Parser) -> Result<Expr, SyntaxError> {
    let sp = p.span();
    if matches!(p.peek(), TokenKind::Star) {
        p.bump();
        return Ok(Expr::new(
            ExprKind::Spread(Box::new(parse_expr(p)?)),
            sp,
        ));
    }
    parse_expr(p)
}

/// `{k: v, ...}` ou `{k: v for vars in it if c}` ; `{}` → dict vide.
pub fn parse_dict(p: &mut Parser, sp: Span) -> Result<Expr, SyntaxError> {
    if matches!(p.peek(), TokenKind::RBrace) {
        p.bump();
        return Ok(Expr::new(ExprKind::DictLit(Vec::new()), sp));
    }
    let k = parse_expr(p)?;
    // `{e}`/`{e, ...}`/`{e for ...}` — set (pas de `:` après le 1er)
    if !matches!(p.peek(), TokenKind::Colon) {
        if matches!(p.peek(), TokenKind::For) {
            let (vars, iter, cond) = parse_comp_tail(p)?;
            p.expect(&TokenKind::RBrace)?;
            return Ok(Expr::new(
                ExprKind::SetComp {
                    expr: Box::new(k),
                    vars,
                    iter: Box::new(iter),
                    cond: cond.map(Box::new),
                },
                sp,
            ));
        }
        let mut items = vec![k];
        while p.eat(&TokenKind::Comma) && !matches!(p.peek(), TokenKind::RBrace) {
            items.push(parse_expr(p)?);
        }
        p.expect(&TokenKind::RBrace)?;
        return Ok(Expr::new(ExprKind::SetLit(items), sp));
    }
    p.expect(&TokenKind::Colon)?;
    let v = parse_expr(p)?;
    if matches!(p.peek(), TokenKind::For) {
        let (vars, iter, cond) = parse_comp_tail(p)?;
        p.expect(&TokenKind::RBrace)?;
        return Ok(Expr::new(
            ExprKind::DictComp {
                k: Box::new(k),
                v: Box::new(v),
                vars,
                iter: Box::new(iter),
                cond: cond.map(Box::new),
            },
            sp,
        ));
    }
    let mut pairs = vec![(k, v)];
    while p.eat(&TokenKind::Comma) && !matches!(p.peek(), TokenKind::RBrace) {
        let k = parse_expr(p)?;
        p.expect(&TokenKind::Colon)?;
        let v = parse_expr(p)?;
        pairs.push((k, v));
    }
    p.expect(&TokenKind::RBrace)?;
    Ok(Expr::new(ExprKind::DictLit(pairs), sp))
}

/// `for vars in iter [if cond]` — queue commune aux compréhensions.
/// Le `for` n'est pas encore consommé à l'entrée.
fn parse_comp_tail(
    p: &mut Parser,
) -> Result<(Vec<String>, Expr, Option<Expr>), SyntaxError> {
    p.bump(); // for
    let mut vars = Vec::new();
    loop {
        match p.bump() {
            TokenKind::Ident(n) => vars.push(n),
            other => {
                return Err(p.err(&format!("variable attendue après 'for', trouvé {other:?}")))
            }
        }
        if !p.eat(&TokenKind::Comma) {
            break;
        }
    }
    p.expect(&TokenKind::In)?;
    // or-level, pas parse_expr : sinon `for x in l if c` serait lu
    // comme un début de ternaire (`l if c else ?`).
    let iter = parse_or_expr(p)?;
    let cond = if p.eat(&TokenKind::If) {
        Some(parse_or_expr(p)?)
    } else {
        None
    };
    Ok((vars, iter, cond))
}
