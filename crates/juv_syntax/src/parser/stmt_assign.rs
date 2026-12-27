//! Assignments: `x = v`, `mut x`, `x += v`, index/attr targets.

use super::expr::{parse_expr, parse_expr_or_tuple};
use super::Parser;
use crate::ast::{Expr, ExprKind, StmtKind};
use crate::token::TokenKind;
use crate::SyntaxError;

/// `[mut] x [: ty] = v` — includes `a = b = v` (chaining) and tuples.
pub(crate) fn parse_assign(
    p: &mut Parser,
    mutable: bool,
) -> Result<StmtKind, SyntaxError> {
    let name = match p.bump() {
        TokenKind::Ident(n) => n,
        _ => return Err(p.err("expected identifier")),
    };
    if p.eat(&TokenKind::Colon) {
        parse_expr(p)?; // type annotation: read, ignored for now
    }
    p.expect(&TokenKind::Assign)?;
    // `a = b = v` — extra `Ident =` targets in a chain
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
    let value = parse_expr_or_tuple(p)?; // `x = 1, 2` → tuple (list)
    if names.len() == 1 {
        Ok(StmtKind::Assign { name: names.pop().unwrap(), mutable, value })
    } else {
        Ok(StmtKind::MultiAssign { names, mutable, value })
    }
}

/// Expression statement: `e`, `e += v`, `e.x = v`, `l[i] = v`.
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
            _ => return Err(p.err("invalid compound assignment target")),
        });
    }
    if p.eat(&TokenKind::Assign) {
        // Target: index `l[i] = v` / attr `o.x = v` (Ident already handled)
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
            _ => Err(p.err("invalid assignment target")),
        };
    }
    Ok(StmtKind::Expr(e))
}

/// `a, b = v` — unpacking (swap: `a, b = b, a`). The RHS is a
/// tuple (list sugar).
pub(crate) fn parse_unpack(p: &mut Parser) -> Result<StmtKind, SyntaxError> {
    let name = match p.bump() {
        TokenKind::Ident(n) => n,
        _ => unreachable!(),
    };
    let mut names = vec![name];
    while p.eat(&TokenKind::Comma) {
        match p.bump() {
            TokenKind::Ident(n) => names.push(n),
            _ => return Err(p.err("expected identifier")),
        }
    }
    p.expect(&TokenKind::Assign)?;
    Ok(StmtKind::Unpack { names, value: parse_expr_or_tuple(p)? })
}

/// Consumes a compound-assignment token and returns the base op.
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
