//! Keywords secondaires : import/from, try, return.

use super::stmt::parse_body;
use super::Parser;
use crate::ast::{Stmt, StmtKind};
use crate::token::TokenKind;
use crate::SyntaxError;

/// `import "lib.juv" [as nom]` — charge et lie un module.
pub(crate) fn parse_import(p: &mut Parser) -> Result<StmtKind, SyntaxError> {
    p.bump(); // import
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
    Ok(StmtKind::Import { path, alias })
}

/// `from "lib.juv" import a, b` — lie des membres du module.
pub(crate) fn parse_from(p: &mut Parser) -> Result<StmtKind, SyntaxError> {
    p.bump(); // from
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
    Ok(StmtKind::FromImport { path, names })
}

/// `foreign "lib": f(a, b) -> int` — déclare un symbole natif (FFI
/// B8). Une déclaration par ligne : pas de corps, `-> ty` optionnel
/// (défaut `none`). L'arité seule compte — les types d'args sont
/// marshalisés à l'appel selon le kind runtime de la valeur.
pub(crate) fn parse_foreign(p: &mut Parser) -> Result<StmtKind, SyntaxError> {
    p.bump(); // foreign
    let lib = match p.bump() {
        TokenKind::Str(s) => s,
        other => {
            return Err(p.err(&format!("bibliothèque \"..dll\" attendue, trouvé {other:?}")))
        }
    };
    p.expect(&TokenKind::Colon)?;
    // B8 suite — bloc multi-déclarations : `foreign "lib":` suivi
    // d'un bloc indenté de déclarations `f(a, b) -> ty`.
    if p.eat(&TokenKind::Newline) {
        p.expect(&TokenKind::Indent)?;
        let mut body = Vec::new();
        loop {
            p.skip_newlines();
            if matches!(p.peek(), TokenKind::Dedent | TokenKind::Eof) {
                p.eat(&TokenKind::Dedent);
                break;
            }
            let sp = p.span();
            body.push(Stmt::new(foreign_decl(p, &lib)?, sp));
        }
        return Ok(StmtKind::Seq { body });
    }
    foreign_decl(p, &lib)
}

/// `f(a, b) -> ty` — une déclaration de symbole dans `lib` ;
/// `struct Name(f: ty, …)` — un layout de struct (FFI pointeur).
fn foreign_decl(
    p: &mut Parser,
    lib: &str,
) -> Result<StmtKind, SyntaxError> {
    let lib = lib.to_string();
    let name = match p.bump() {
        TokenKind::Ident(n) => n,
        other => {
            return Err(p.err(&format!("symbole attendu, trouvé {other:?}")))
        }
    };
    // `struct Point(x: int, y: float)` — `struct` = ident contextuel.
    if name == "struct" {
        let name = match p.bump() {
            TokenKind::Ident(n) => n,
            other => {
                return Err(p.err(&format!(
                    "nom de struct attendu, trouvé {other:?}"
                )))
            }
        };
        p.expect(&TokenKind::LParen)?;
        let mut fields = Vec::new();
        if !matches!(p.peek(), TokenKind::RParen) {
            loop {
                let f = match p.bump() {
                    TokenKind::Ident(n) => n,
                    other => {
                        return Err(p.err(&format!(
                            "champ attendu, trouvé {other:?}"
                        )))
                    }
                };
                p.expect(&TokenKind::Colon)?;
                let t = match p.bump() {
                    TokenKind::Ident(n) => n,
                    other => {
                        return Err(p.err(&format!(
                            "type attendu, trouvé {other:?}"
                        )))
                    }
                };
                fields.push((f, t));
                if !p.eat(&TokenKind::Comma) {
                    break;
                }
            }
        }
        p.expect(&TokenKind::RParen)?;
        return Ok(StmtKind::ForeignStruct { lib, name, fields });
    }
    p.expect(&TokenKind::LParen)?;
    let mut params = Vec::new();
    if !matches!(p.peek(), TokenKind::RParen) {
        loop {
            match p.bump() {
                TokenKind::Ident(n) => params.push(n),
                other => {
                    return Err(p.err(&format!("paramètre attendu, trouvé {other:?}")))
                }
            }
            if !p.eat(&TokenKind::Comma) {
                break;
            }
        }
    }
    p.expect(&TokenKind::RParen)?;
    let ret = if p.eat(&TokenKind::Arrow) {
        match p.bump() {
            TokenKind::Ident(n) => Some(n),
            TokenKind::NoneLit => Some("none".into()),
            other => {
                return Err(p.err(&format!("type de retour attendu, trouvé {other:?}")))
            }
        }
    } else {
        None
    };
    Ok(StmtKind::Foreign { lib, name, params, ret })
}

/// `try: body except [T] [as e]: ... finally: always` — clauses
/// multiples ; type optionnel ; `except:` nu = catch-all.
pub(crate) fn parse_try(p: &mut Parser) -> Result<Stmt, SyntaxError> {
    use crate::ast::ExceptClause;
    use super::expr::parse_or_expr;
    let sp = p.span();
    p.bump(); // try
    let body = parse_body(p)?;
    let mut excepts = Vec::new();
    let mut finally_ = None;
    loop {
        p.skip_newlines();
        match p.peek() {
            TokenKind::Except => {
                p.bump();
                // `except T as e:` / `except T:` / `except e:` (binding
                // catch-all) / `except:` nu
                let ty = if matches!(
                    p.peek(),
                    TokenKind::Colon | TokenKind::Newline
                ) {
                    None
                } else {
                    Some(parse_or_expr(p)?)
                };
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
                excepts.push(ExceptClause { ty, name, body: parse_body(p)? });
            }
            TokenKind::Finally => {
                p.bump();
                finally_ = Some(parse_body(p)?);
                break;
            }
            _ => break,
        }
    }
    if excepts.is_empty() && finally_.is_none() {
        return Err(p.err("try sans except ni finally"));
    }
    Ok(Stmt::new(StmtKind::Try { body, excepts, finally_ }, sp))
}

/// `return` nu → none ; sinon valeur (tuple possible).
pub(crate) fn parse_return(
    p: &mut Parser,
    sp: crate::Span,
) -> Result<StmtKind, SyntaxError> {
    use crate::ast::{Expr, ExprKind};
    use super::expr::parse_expr_or_tuple;
    p.bump(); // return
    if matches!(
        p.peek(),
        TokenKind::Newline | TokenKind::Dedent | TokenKind::Eof
    ) {
        Ok(StmtKind::Return(Expr::new(ExprKind::NoneLit, sp)))
    } else {
        Ok(StmtKind::Return(parse_expr_or_tuple(p)?))
    }
}
