//! Assignations : `x = v`, `mut x`, `x += v`, cibles index/attr.

use super::expr::{parse_expr, parse_expr_or_tuple};
use super::Parser;
use crate::ast::{Expr, ExprKind, StmtKind};
use crate::token::TokenKind;
use crate::SyntaxError;

/// `[mut] x [: ty] = v` — inclut `a = b = v` (chaînage) et tuples.
pub(crate) fn parse_assign(
    p: &mut Parser,
    mutable: bool,
) -> Result<StmtKind, SyntaxError> {
    let name = match p.bump() {
        TokenKind::Ident(n) => n,
        _ => return Err(p.err("identifiant attendu")),
    };
    if p.eat(&TokenKind::Colon) {
        parse_expr(p)?; // annotation de type : lue, ignorée pour l'instant
    }
    p.expect(&TokenKind::Assign)?;
    // `a = b = v` — cibles supplémentaires `Ident =` en chaîne
    let mut names = vec![name];
    while matches!(p.peek(), TokenKind::Ident(_))
        && matches!(p.peek_n(1), TokenKind::Assign)
    {
        match p.bump() {
            TokenKind::Ident(n) => names.push(n),
            _ => unreachable!(),
        }
        p.bump(); // '='
    }
    let value = parse_expr_or_tuple(p)?; // `x = 1, 2` → tuple (liste)
    if names.len() == 1 {
        Ok(StmtKind::Assign { name: names.pop().unwrap(), mutable, value })
    } else {
        Ok(StmtKind::MultiAssign { names, mutable, value })
    }
}

/// Statement-expression : `e`, `e += v`, `e.x = v`, `l[i] = v`.
pub(crate) fn parse_expr_stmt(
    p: &mut Parser,
    sp: crate::Span,
) -> Result<StmtKind, SyntaxError> {
    let e = parse_expr(p)?;
    if let Some(op) = eat_aug(p) {
        // `x += v` → `x = x + v` ; `l[i] += v` → `l[i] = l[i] + v`
        let value = parse_expr(p)?;
        let aug = Expr::new(
            ExprKind::Binary {
                op,
                lhs: Box::new(e.clone()),
                rhs: Box::new(value),
            },
            sp,
        );
        return Ok(match e.kind {
            ExprKind::Ident(name) => StmtKind::Assign {
                name,
                mutable: false,
                value: aug,
            },
            ExprKind::Index { obj, index } => StmtKind::IndexAssign {
                target: *obj,
                index: *index,
                value: aug,
            },
            ExprKind::Attr { obj, name } => StmtKind::AttrAssign {
                obj: *obj,
                name,
                value: aug,
            },
            _ => return Err(p.err("cible d'assignation composée invalide")),
        });
    }
    if p.eat(&TokenKind::Assign) {
        // Cible : index `l[i] = v` / attr `o.x = v` (Ident déjà traité)
        return match e.kind {
            ExprKind::Index { obj, index } => {
                let value = parse_expr(p)?;
                Ok(StmtKind::IndexAssign {
                    target: *obj,
                    index: *index,
                    value,
                })
            }
            ExprKind::Attr { obj, name } => {
                let value = parse_expr(p)?;
                Ok(StmtKind::AttrAssign { obj: *obj, name, value })
            }
            _ => Err(p.err("cible d'assignation invalide")),
        };
    }
    Ok(StmtKind::Expr(e))
}

/// Consomme un token d'assignation composée et rend l'op de base.
fn eat_aug(p: &mut Parser) -> Option<crate::ast::BinOp> {
    let op = match p.peek() {
        TokenKind::AddEq => crate::ast::BinOp::Add,
        TokenKind::SubEq => crate::ast::BinOp::Sub,
        TokenKind::MulEq => crate::ast::BinOp::Mul,
        TokenKind::DivEq => crate::ast::BinOp::Div,
        TokenKind::ModEq => crate::ast::BinOp::Mod,
        TokenKind::PowEq => crate::ast::BinOp::Pow,
        TokenKind::FloorDivEq => crate::ast::BinOp::FloorDiv,
        _ => return None,
    };
    p.bump();
    Some(op)
}
