//! Parsing des statements : def, if/elif/else, while, for, seq,
//! return, assign, expression. Les blocs reposent sur INDENT/DEDENT.

use super::expr::{parse_expr, parse_expr_or_tuple};
use super::Parser;
use crate::ast::{Expr, ExprKind, Stmt, StmtKind};
use crate::token::TokenKind;
use crate::SyntaxError;

/// Parse un bloc : soit des statements jusqu'à `stop` (niveau module,
/// stop = Eof), soit un bloc `:` + INDENT ... DEDENT.
/// `depth == 0` → module ; `> 0` → attend un bloc indenté.
pub fn parse_block(p: &mut Parser, depth: u32) -> Result<Vec<Stmt>, SyntaxError> {
    let mut stmts = Vec::new();
    loop {
        p.skip_newlines();
        match p.peek() {
            TokenKind::Eof | TokenKind::Dedent if depth == 0 => {
                p.eat(&TokenKind::Dedent);
                break;
            }
            TokenKind::Dedent | TokenKind::Eof if depth > 0 => {
                p.eat(&TokenKind::Dedent);
                break;
            }
            _ => stmts.push(parse_stmt(p)?),
        }
    }
    Ok(stmts)
}

/// Après `:` : statement inline OU bloc indenté.
pub(crate) fn parse_body(p: &mut Parser) -> Result<Vec<Stmt>, SyntaxError> {
    p.expect(&TokenKind::Colon)?;
    if p.eat(&TokenKind::Newline) {
        p.expect(&TokenKind::Indent)?;
        parse_block(p, 1)
    } else {
        Ok(vec![parse_stmt(p)?])
    }
}

fn parse_stmt(p: &mut Parser) -> Result<Stmt, SyntaxError> {
    let sp = p.span();
    use super::stmt_kw::*;
    let kind = match p.peek() {
        TokenKind::Def => parse_def(p)?,
        TokenKind::Return => {
            p.bump();
            // `return` nu → none ; sinon valeur (tuple possible)
            if matches!(
                p.peek(),
                TokenKind::Newline | TokenKind::Dedent | TokenKind::Eof
            ) {
                StmtKind::Return(Expr::new(ExprKind::NoneLit, sp))
            } else {
                StmtKind::Return(parse_expr_or_tuple(p)?)
            }
        }
        TokenKind::Try => return parse_try(p),
        TokenKind::Raise => {
            p.bump();
            StmtKind::Raise(parse_expr(p)?)
        }
        TokenKind::Yield => {
            p.bump();
            StmtKind::Yield(parse_expr_or_tuple(p)?)
        }
        TokenKind::Import => {
            p.bump();
            let path = match p.bump() {
                TokenKind::Str(s) => s,
                other => {
                    return Err(p.err(&format!("chemin \"..juv\" attendu, trouvé {other:?}")))
                }
            };
            let alias = if p.eat(&TokenKind::As) {
                match p.bump() {
                    TokenKind::Ident(n) => Some(n),
                    other => return Err(p.err(&format!("alias attendu, trouvé {other:?}"))),
                }
            } else {
                None
            };
            StmtKind::Import { path, alias }
        }
        TokenKind::From => {
            p.bump();
            let path = match p.bump() {
                TokenKind::Str(s) => s,
                other => {
                    return Err(p.err(&format!("chemin \"..juv\" attendu, trouvé {other:?}")))
                }
            };
            if !p.eat(&TokenKind::Import) {
                return Err(p.err("'import' attendu après from \"chemin\""));
            }
            let mut names = Vec::new();
            loop {
                match p.bump() {
                    TokenKind::Ident(n) => names.push(n),
                    other => {
                        return Err(p.err(&format!("membre attendu, trouvé {other:?}")))
                    }
                }
                if !p.eat(&TokenKind::Comma) {
                    break;
                }
            }
            StmtKind::FromImport { path, names }
        }
        TokenKind::Class => parse_class(p)?,
        // `@d` + `def`/`class` — désucré en `f = d(f)` (proche d'abord)
        TokenKind::At => {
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
                TokenKind::Def => parse_def(p)?,
                TokenKind::Class => parse_class(p)?,
                _ => return Err(p.err("décorateur sans def/class")),
            };
            match &mut kind {
                StmtKind::FnDef { decorators, .. }
                | StmtKind::Class { decorators, .. } => *decorators = decs,
                _ => unreachable!(),
            }
            kind
        }
        TokenKind::If => return parse_if(p),
        TokenKind::While => return parse_while(p),
        TokenKind::For => return parse_for(p),
        TokenKind::Seq => {
            p.bump();
            StmtKind::Seq { body: parse_body(p)? }
        }
        TokenKind::Assert => {
            p.bump();
            let cond = parse_expr(p)?;
            let msg = if p.eat(&TokenKind::Comma) {
                Some(parse_expr(p)?)
            } else {
                None
            };
            StmtKind::Assert { cond, msg }
        }
        TokenKind::Break => {
            p.bump();
            StmtKind::Break
        }
        TokenKind::Pass => {
            p.bump();
            StmtKind::Pass
        }
        TokenKind::Continue => {
            p.bump();
            StmtKind::Continue
        }
        TokenKind::Mut => {
            p.bump();
            parse_assign(p, true)?
        }
        TokenKind::Ident(_)
            if matches!(p.peek_n(1), TokenKind::Assign | TokenKind::Colon) =>
        {
            parse_assign(p, false)?
        }
        TokenKind::Ident(_) if matches!(p.peek_n(1), TokenKind::Comma) => {
            // `a, b = v` — dépaquetage (swap : `a, b = b, a`)
            let name = match p.bump() {
                TokenKind::Ident(n) => n,
                _ => unreachable!(),
            };
            let mut names = vec![name];
            while p.eat(&TokenKind::Comma) {
                match p.bump() {
                    TokenKind::Ident(n) => names.push(n),
                    _ => return Err(p.err("identifiant attendu")),
                }
            }
            p.expect(&TokenKind::Assign)?;
            // `a, b = b, a` — le RHS est un tuple (sucre liste)
            StmtKind::Unpack { names, value: parse_expr_or_tuple(p)? }
        }
        _ => {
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
                match e.kind {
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
                }
            } else if p.eat(&TokenKind::Assign) {
                // Cible : index `l[i] = v` (Ident déjà traité plus haut)
                match e.kind {
                    ExprKind::Index { obj, index } => {
                        let value = parse_expr(p)?;
                        StmtKind::IndexAssign {
                            target: *obj,
                            index: *index,
                            value,
                        }
                    }
                    ExprKind::Attr { obj, name } => {
                        let value = parse_expr(p)?;
                        StmtKind::AttrAssign { obj: *obj, name, value }
                    }
                    _ => return Err(p.err("cible d'assignation invalide")),
                }
            } else {
                StmtKind::Expr(e)
            }
        }
    };
    Ok(Stmt::new(kind, sp))
}

/// `class Nom(Base):` — héritage simple (expr : valeur classe).
fn parse_class(p: &mut Parser) -> Result<StmtKind, SyntaxError> {
    p.bump(); // class
    let name = match p.bump() {
        TokenKind::Ident(n) => n,
        other => return Err(p.err(&format!("nom de classe attendu, trouvé {other:?}"))),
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