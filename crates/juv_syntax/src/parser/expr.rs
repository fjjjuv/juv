//! Parsing des expressions : chaîne de priorité (or → and → cmp →
//! add → mul → unary → postfix). Les atomes sont dans `atom.rs`.

use super::atom::parse_postfix;
use super::Parser;
use crate::ast::{BinOp, Expr, ExprKind, UnOp};
use crate::token::TokenKind;
use crate::SyntaxError;

/// Entrée : expression (priorité la plus basse).
pub fn parse_expr(p: &mut Parser) -> Result<Expr, SyntaxError> {
    parse_or(p)
}

fn parse_or(p: &mut Parser) -> Result<Expr, SyntaxError> {
    let mut lhs = parse_and(p)?;
    while matches!(p.peek(), TokenKind::Or) {
        let sp = lhs.span;
        p.bump();
        let rhs = parse_and(p)?;
        lhs = Expr::new(binary(BinOp::Or, lhs, rhs), sp);
    }
    Ok(lhs)
}

fn parse_and(p: &mut Parser) -> Result<Expr, SyntaxError> {
    let mut lhs = parse_cmp(p)?;
    while matches!(p.peek(), TokenKind::And) {
        let sp = lhs.span;
        p.bump();
        let rhs = parse_cmp(p)?;
        lhs = Expr::new(binary(BinOp::And, lhs, rhs), sp);
    }
    Ok(lhs)
}

fn parse_cmp(p: &mut Parser) -> Result<Expr, SyntaxError> {
    let lhs = parse_add(p)?;
    let op = match p.peek() {
        TokenKind::Eq => BinOp::Eq,
        TokenKind::Ne => BinOp::Ne,
        TokenKind::Lt => BinOp::Lt,
        TokenKind::Gt => BinOp::Gt,
        TokenKind::Le => BinOp::Le,
        TokenKind::Ge => BinOp::Ge,
        _ => return Ok(lhs),
    };
    let sp = lhs.span;
    p.bump();
    let rhs = parse_add(p)?;
    Ok(Expr::new(binary(op, lhs, rhs), sp))
}

fn parse_add(p: &mut Parser) -> Result<Expr, SyntaxError> {
    let mut lhs = parse_mul(p)?;
    loop {
        let op = match p.peek() {
            TokenKind::Plus => BinOp::Add,
            TokenKind::Minus => BinOp::Sub,
            _ => break,
        };
        let sp = lhs.span;
        p.bump();
        let rhs = parse_mul(p)?;
        lhs = Expr::new(binary(op, lhs, rhs), sp);
    }
    Ok(lhs)
}

fn parse_mul(p: &mut Parser) -> Result<Expr, SyntaxError> {
    let mut lhs = parse_unary(p)?;
    loop {
        let op = match p.peek() {
            TokenKind::Star => BinOp::Mul,
            TokenKind::Slash => BinOp::Div,
            TokenKind::Percent => BinOp::Mod,
            _ => break,
        };
        let sp = lhs.span;
        p.bump();
        let rhs = parse_unary(p)?;
        lhs = Expr::new(binary(op, lhs, rhs), sp);
    }
    Ok(lhs)
}

fn parse_unary(p: &mut Parser) -> Result<Expr, SyntaxError> {
    let sp = p.span();
    match p.peek() {
        TokenKind::Minus => {
            p.bump();
            let e = parse_unary(p)?;
            Ok(Expr::new(ExprKind::Unary { op: UnOp::Neg, operand: Box::new(e) }, sp))
        }
        TokenKind::Not => {
            p.bump();
            let e = parse_unary(p)?;
            Ok(Expr::new(ExprKind::Unary { op: UnOp::Not, operand: Box::new(e) }, sp))
        }
        _ => parse_postfix(p),
    }
}

pub fn binary(op: BinOp, lhs: Expr, rhs: Expr) -> ExprKind {
    ExprKind::Binary { op, lhs: Box::new(lhs), rhs: Box::new(rhs) }
}
