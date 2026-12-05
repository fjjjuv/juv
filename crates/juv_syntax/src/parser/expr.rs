//! Parsing des expressions : chaîne de priorité (or → and → cmp →
//! add → mul → unary → postfix). Les atomes sont dans `atom.rs`.

use super::atom::parse_postfix;
use super::Parser;
use crate::ast::{BinOp, Expr, ExprKind, UnOp};
use crate::token::TokenKind;
use crate::SyntaxError;

/// Entrée : expression (priorité la plus basse).
pub fn parse_expr(p: &mut Parser) -> Result<Expr, SyntaxError> {
    parse_ternary(p)
}

/// `a if c else b` — le plus lâche de tous, assoc droite.
fn parse_ternary(p: &mut Parser) -> Result<Expr, SyntaxError> {
    let lhs = parse_or(p)?;
    if matches!(p.peek(), TokenKind::If) {
        let sp = lhs.span;
        p.bump();
        let cond = parse_or(p)?;
        p.expect(&TokenKind::Else)?;
        let else_ = parse_ternary(p)?;
        return Ok(Expr::new(
            ExprKind::Ternary {
                cond: Box::new(cond),
                then: Box::new(lhs),
                else_: Box::new(else_),
            },
            sp,
        ));
    }
    Ok(lhs)
}

/// Tuple sucre en position de valeur : `a, b` → liste `[a, b]`.
/// Utilisé pour `x = 1, 2`, `a, b = b, a`, `return a, b`.
/// Le tuple Juv = liste (mutabilité non distinguée en M1).
pub fn parse_expr_or_tuple(p: &mut Parser) -> Result<Expr, SyntaxError> {
    let first = parse_expr(p)?;
    if !matches!(p.peek(), TokenKind::Comma) {
        return Ok(first);
    }
    let sp = first.span;
    let mut items = vec![first];
    while p.eat(&TokenKind::Comma) {
        // fin de ligne / fermante → virgule traînante (`x = a,`)
        if matches!(
            p.peek(),
            TokenKind::Newline
                | TokenKind::Dedent
                | TokenKind::Eof
                | TokenKind::RParen
                | TokenKind::RBracket
                | TokenKind::RBrace
                | TokenKind::Colon
        ) {
            break;
        }
        items.push(parse_expr(p)?);
    }
    Ok(Expr::new(ExprKind::List(items), sp))
}

/// `or`-level — utilisé par les compréhensions : `for x in it if c`
/// parse `it`/`c` sans ternaire (comme Python, sinon le `if` du
/// filtre serait avalé par `a if c else b`).
pub fn parse_or_expr(p: &mut Parser) -> Result<Expr, SyntaxError> {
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
    // `not` préfixe : lie plus lâche que les comparaisons
    // (`not x in l` = `not (x in l)`, sémantique Python).
    if matches!(p.peek(), TokenKind::Not)
        && !matches!(p.peek_n(1), TokenKind::In)
    {
        let sp = p.span();
        p.bump();
        let inner = parse_cmp(p)?;
        return Ok(Expr::new(
            ExprKind::Unary { op: UnOp::Not, operand: Box::new(inner) },
            sp,
        ));
    }
    let lhs = parse_add(p)?;
    let sp = lhs.span;
    // Boucle de comparaisons : `a < b < c` → chaîne (éval unique du milieu)
    let mut ops: Vec<(BinOp, Expr)> = Vec::new();
    loop {
        // Opérateurs à deux mots : `not in`, `is not`
        let op = match (p.peek(), p.peek_n(1)) {
            (TokenKind::Not, TokenKind::In) => {
                p.bump();
                BinOp::NotIn
            }
            (TokenKind::Is, TokenKind::Not) => {
                p.bump();
                BinOp::IsNot
            }
            (TokenKind::Eq, _) => BinOp::Eq,
            (TokenKind::Ne, _) => BinOp::Ne,
            (TokenKind::Lt, _) => BinOp::Lt,
            (TokenKind::Gt, _) => BinOp::Gt,
            (TokenKind::Le, _) => BinOp::Le,
            (TokenKind::Ge, _) => BinOp::Ge,
            (TokenKind::In, _) => BinOp::In,
            (TokenKind::Is, _) => BinOp::Is,
            _ => break,
        };
        p.bump();
        let rhs = parse_add(p)?;
        ops.push((op, rhs));
    }
    match ops.len() {
        0 => Ok(lhs),
        1 => {
            let (op, rhs) = ops.pop().unwrap();
            Ok(Expr::new(binary(op, lhs, rhs), sp))
        }
        _ => Ok(Expr::new(ExprKind::CmpChain { first: Box::new(lhs), ops }, sp)),
    }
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
            TokenKind::FloorDiv => BinOp::FloorDiv,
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
        _ => parse_pow(p),
    }
}

/// `**` — au-dessus de l'unaire à gauche (`-2**2` = `-(2**2)`),
/// associatif à droite et unaire accepté à droite (`2**-1`, `a**b**c`).
fn parse_pow(p: &mut Parser) -> Result<Expr, SyntaxError> {
    let lhs = parse_postfix(p)?;
    if matches!(p.peek(), TokenKind::Pow) {
        let sp = lhs.span;
        p.bump();
        let rhs = parse_unary(p)?;
        return Ok(Expr::new(binary(BinOp::Pow, lhs, rhs), sp));
    }
    Ok(lhs)
}

pub fn binary(op: BinOp, lhs: Expr, rhs: Expr) -> ExprKind {
    ExprKind::Binary { op, lhs: Box::new(lhs), rhs: Box::new(rhs) }
}
