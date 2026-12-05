//! Atomes et suffixes : littéraux, identifiants, parenthèses, listes,
//! appels `f(...)`, suffixe `?`.

use super::expr::parse_expr;
use super::fstr::parse_fstr;
use super::lit::{parse_dict, parse_list};
use super::Parser;
use crate::ast::{Expr, ExprKind};
use crate::token::TokenKind;
use crate::{Span, SyntaxError};

/// Suffixes : appels `f(args)`, index `e[i]` et `expr?`, enchaînables.
pub fn parse_postfix(p: &mut Parser) -> Result<Expr, SyntaxError> {
    let mut e = parse_atom(p)?;
    loop {
        let sp = e.span;
        match p.peek() {
            TokenKind::LParen => e = parse_call(p, e, sp)?,
            TokenKind::LBracket => {
                p.bump();
                e = parse_index_or_slice(p, e, sp)?;
            }
            // `e.name` → Attr (membre de module) ;
            // `e.name(args)` → MethodCall (dispatch à l'exécution :
            // module → membre appelé ; sinon sucre `name(e, args)`)
            TokenKind::Dot => {
                p.bump();
                let name = match p.bump() {
                    TokenKind::Ident(n) => n,
                    other => return Err(p.err(&format!("membre attendu, trouvé {other:?}"))),
                };
                if matches!(p.peek(), TokenKind::LParen) {
                    p.bump();
                    let args = parse_args(p)?;
                    e = Expr::new(
                        ExprKind::MethodCall { obj: Box::new(e), name, args },
                        sp,
                    );
                } else {
                    e = Expr::new(
                        ExprKind::Attr { obj: Box::new(e), name },
                        sp,
                    );
                }
            }
            TokenKind::Question => {
                p.bump();
                e = Expr::new(ExprKind::Try(Box::new(e)), sp);
            }
            _ => break,
        }
    }
    Ok(e)
}

/// `e[i]` ou `e[a:b]` / `e[a:b:pas]` — bornes optionnelles.
fn parse_index_or_slice(p: &mut Parser, obj: Expr, sp: Span) -> Result<Expr, SyntaxError> {
    // `:` tout de suite → slice sans borne basse (`e[:b]`)
    let lo = if matches!(p.peek(), TokenKind::Colon) {
        None
    } else {
        Some(parse_expr(p)?)
    };
    if !p.eat(&TokenKind::Colon) {
        let idx = lo.ok_or_else(|| p.err("index attendu"))?;
        p.expect(&TokenKind::RBracket)?;
        return Ok(Expr::new(
            ExprKind::Index { obj: Box::new(obj), index: Box::new(idx) },
            sp,
        ));
    }
    let hi = if matches!(p.peek(), TokenKind::RBracket | TokenKind::Colon) {
        None
    } else {
        Some(parse_expr(p)?)
    };
    let step = if p.eat(&TokenKind::Colon) {
        if matches!(p.peek(), TokenKind::RBracket) {
            None
        } else {
            Some(parse_expr(p)?)
        }
    } else {
        None
    };
    p.expect(&TokenKind::RBracket)?;
    Ok(Expr::new(
        ExprKind::Slice {
            obj: Box::new(obj),
            lo: lo.map(Box::new),
            hi: hi.map(Box::new),
            step: step.map(Box::new),
        },
        sp,
    ))
}

fn parse_call(p: &mut Parser, func: Expr, sp: Span) -> Result<Expr, SyntaxError> {
    p.bump(); // (
    let args = parse_args(p)?;
    Ok(Expr::new(ExprKind::Call { func: Box::new(func), args }, sp))
}

fn parse_args(p: &mut Parser) -> Result<Vec<Expr>, SyntaxError> {
    let mut args = Vec::new();
    if !matches!(p.peek(), TokenKind::RParen) {
        loop {
            args.push(parse_arg(p)?);
            // virgule traînante autorisée : `f(a, b,)`
            if !p.eat(&TokenKind::Comma) || matches!(p.peek(), TokenKind::RParen) {
                break;
            }
        }
    }
    p.expect(&TokenKind::RParen)?;
    Ok(args)
}

/// Un argument : `*l` (éclaté), `**d` (dict→kwargs), `x = e` (nommé)
/// ou positionnel.
fn parse_arg(p: &mut Parser) -> Result<Expr, SyntaxError> {
    let sp = p.span();
    if matches!(p.peek(), TokenKind::Star) {
        p.bump();
        return Ok(Expr::new(
            ExprKind::Spread(Box::new(parse_expr(p)?)),
            sp,
        ));
    }
    if matches!(p.peek(), TokenKind::Pow) {
        p.bump();
        return Ok(Expr::new(
            ExprKind::KwSpread(Box::new(parse_expr(p)?)),
            sp,
        ));
    }
    if let TokenKind::Ident(n) = p.peek() {
        if matches!(p.peek_n(1), TokenKind::Assign) {
            let name = n.clone();
            p.bump(); // ident
            p.bump(); // '='
            return Ok(Expr::new(
                ExprKind::Kwarg { name, value: Box::new(parse_expr(p)?) },
                sp,
            ));
        }
    }
    parse_expr(p)
}

fn parse_atom(p: &mut Parser) -> Result<Expr, SyntaxError> {
    let sp = p.span();
    let kind = match p.bump() {
        TokenKind::Int(v) => ExprKind::Int(v),
        TokenKind::Float(v) => ExprKind::Float(v),
        TokenKind::Str(s) => ExprKind::Str(s),
        TokenKind::FStr(raw) => return parse_fstr(&raw, sp),
        TokenKind::Bool(b) => ExprKind::Bool(b),
        TokenKind::NoneLit => ExprKind::NoneLit,
        TokenKind::Ident(name) => ExprKind::Ident(name),
        // `lambda p, q: expr` — params puis ':' puis corps
        TokenKind::Lambda => {
            let mut params = Vec::new();
            while matches!(p.peek(), TokenKind::Ident(_)) {
                let TokenKind::Ident(n) = p.bump() else {
                    unreachable!()
                };
                params.push(n);
                if !p.eat(&TokenKind::Comma) {
                    break;
                }
            }
            p.expect(&TokenKind::Colon)?;
            let body = parse_expr(p)?;
            return Ok(Expr::new(
                ExprKind::Lambda { params, body: Box::new(body) },
                sp,
            ));
        }
        TokenKind::LParen => {
            let e = parse_expr(p)?;
            // `(a, b)` / `(a,)` — tuple entre parenthèses → liste
            if matches!(p.peek(), TokenKind::Comma) {
                let mut items = vec![e];
                while p.eat(&TokenKind::Comma)
                    && !matches!(p.peek(), TokenKind::RParen)
                {
                    items.push(parse_expr(p)?);
                }
                p.expect(&TokenKind::RParen)?;
                return Ok(Expr::new(ExprKind::List(items), sp));
            }
            p.expect(&TokenKind::RParen)?;
            return Ok(e);
        }
        TokenKind::LBracket => return parse_list(p, sp),
        TokenKind::LBrace => return parse_dict(p, sp),
        other => return Err(p.err(&format!("expression attendue, trouvé {other:?}"))),
    };
    Ok(Expr::new(kind, sp))
}

// Listes/dicts littéraux et compréhensions → `lit.rs`.

