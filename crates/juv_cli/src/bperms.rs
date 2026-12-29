//! Scan AST au build (zero-config) — marche les `.juv` du bundle
//! et collecte ce que le code utilise vraiment : `ask_permission` /
//! `has_permission("x")` littéral → perm dans le manifeste (union
//! avec `perms:`), arg non littéral → warning ; `wired_*` → `usb`.
//! Le manifeste Android reflète le code, pas la doc.

use juv_syntax::ast::{Expr, ExprKind, Stmt, StmtKind};
use std::collections::BTreeSet;
use std::path::PathBuf;

/// Perms + wired détectés dans les sources du bundle.
#[derive(Default)]
pub struct Found {
    pub perms: BTreeSet<String>,
    pub usb: bool,
    pub dyn_perm: bool,
}

pub fn detected(files: &[PathBuf]) -> Found {
    let mut f = Found::default();
    for p in files {
        if let Ok(src) = juv_eval::read_source(p) {
            if let Ok(m) = juv_syntax::parse_source(&src) {
                walk_stmts(&m.stmts, &mut f);
            }
        }
    }
    f
}

fn walk_stmts(stmts: &[Stmt], f: &mut Found) {
    use StmtKind::*;
    for s in stmts {
        match &s.kind {
            FnDef { defaults, decorators, body, .. } => {
                defaults.iter().flatten().chain(decorators).for_each(|e| walk(e, f));
                walk_stmts(body, f);
            }
            If { arms, else_ } => {
                arms.iter().for_each(|(c, b)| { walk(c, f); walk_stmts(b, f) });
                else_.iter().for_each(|b| walk_stmts(b, f));
            }
            While { cond, body, else_ } | For { iter: cond, body, else_, .. } => {
                walk(cond, f);
                walk_stmts(body, f);
                else_.iter().for_each(|b| walk_stmts(b, f));
            }
            Try { body, excepts, finally_ } => {
                walk_stmts(body, f);
                for x in excepts {
                    x.ty.iter().for_each(|e| walk(e, f));
                    walk_stmts(&x.body, f);
                }
                finally_.iter().for_each(|b| walk_stmts(b, f));
            }
            Match { subject, arms } => {
                walk(subject, f);
                for (p, g, b) in arms {
                    walk(p, f);
                    g.iter().for_each(|e| walk(e, f));
                    walk_stmts(b, f);
                }
            }
            Class { base, decorators, body, .. } => {
                base.iter().chain(decorators).for_each(|e| walk(e, f));
                walk_stmts(body, f);
            }
            With { expr, body, .. } => { walk(expr, f); walk_stmts(body, f) }
            Seq { body } | Requires { body } | Ensures { body } | State { body } => {
                walk_stmts(body, f)
            }
            Return(e) | Raise(e) | Yield(e) | Expr(e) => walk(e, f),
            Assign { value, .. } | Unpack { value, .. } | MultiAssign { value, .. } => {
                walk(value, f)
            }
            IndexAssign { target, index, value } => {
                [target, index, value].iter().for_each(|e| walk(e, f))
            }
            AttrAssign { obj, value, .. } => { walk(obj, f); walk(value, f) }
            Assert { cond, msg } => { walk(cond, f); msg.iter().for_each(|e| walk(e, f)) }
            Del { targets } => targets.iter().for_each(|e| walk(e, f)),
            _ => {}
        }
    }
}

fn walk(e: &Expr, f: &mut Found) {
    use ExprKind::*;
    match &e.kind {
        Call { func, args } => {
            if let Ident(n) = &func.kind {
                match n.as_str() {
                    "ask_permission" | "has_permission" => match args.first().map(|a| &a.kind) {
                        Some(Str(p)) => { f.perms.insert(p.clone()); }
                        _ => f.dyn_perm = true,
                    },
                    n if n.starts_with("wired_") => f.usb = true,
                    _ => {}
                }
            }
            walk(func, f);
            args.iter().for_each(|a| walk(a, f));
        }
        MethodCall { obj, args, .. } => {
            walk(obj, f);
            args.iter().for_each(|a| walk(a, f));
        }
        Binary { lhs, rhs, .. } => { walk(lhs, f); walk(rhs, f) }
        Unary { operand, .. } | Spread(operand) | KwSpread(operand) | Try(operand) => {
            walk(operand, f)
        }
        Kwarg { value, .. } | Lambda { body: value, .. } => walk(value, f),
        List(v) | SetLit(v) => v.iter().for_each(|x| walk(x, f)),
        DictLit(v) => v.iter().for_each(|(k, x)| { walk(k, f); walk(x, f) }),
        ListComp { expr, iter, cond, .. } | SetComp { expr, iter, cond, .. } => {
            walk(expr, f); walk(iter, f); cond.iter().for_each(|c| walk(c, f));
        }
        DictComp { k, v, iter, cond, .. } => {
            walk(k, f); walk(v, f); walk(iter, f); cond.iter().for_each(|c| walk(c, f));
        }
        Ternary { cond, then, else_ } => [cond, then, else_].iter().for_each(|x| walk(x, f)),
        CmpChain { first, ops } => {
            walk(first, f);
            ops.iter().for_each(|(_, x)| walk(x, f));
        }
        Attr { obj, .. } => walk(obj, f),
        Index { obj, index } => { walk(obj, f); walk(index, f) }
        Slice { obj, lo, hi, step } => {
            walk(obj, f);
            [lo.as_deref(), hi.as_deref(), step.as_deref()]
                .into_iter()
                .flatten()
                .for_each(|x| walk(x, f));
        }
        FStr(ps) => ps.iter().for_each(|p| {
            if let juv_syntax::ast::FPart::Expr(x) = p { walk(x, f) }
        }),
        _ => {}
    }
}

