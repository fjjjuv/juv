//! Expressions → C (sous-ensemble int v0). `None` = hors périmètre.
//!
//! Ops : + - * % // == != < > <= >= && || !x -x ternaire.
//! `/` (→ float en Juv), `**`, `in`, `is` → interprétés.

use crate::c_name;
use juv_gsp::{Graph, NodeId, NodeKind};

pub(crate) fn expr(
    g: &Graph,
    id: NodeId,
    known: &dyn Fn(&str) -> bool,
) -> Option<String> {
    use NodeKind::*;
    match g.kind(id) {
        Int(v) => Some(format!("{v}LL")),
        Bool(b) => Some(if *b { "1".into() } else { "0".into() }),
        Ident(n) => Some(n.clone()),
        Binary { op, lhs, rhs } => {
            let (l, r) = (expr(g, *lhs, known)?, expr(g, *rhs, known)?);
            let op_s = match op {
                0 => "+",
                1 => "-",
                2 => "*",
                4 => "%",
                5 => "==",
                6 => "!=",
                7 => "<",
                8 => ">",
                9 => "<=",
                10 => ">=",
                11 => "&&",
                12 => "||",
                14 => return Some(format!("juv_fdiv({l}, {r})")),
                _ => return None, // / ** in is is-not not-in
            };
            Some(format!("({l} {op_s} {r})"))
        }
        Unary { op: 0, operand } => {
            Some(format!("(-{})", expr(g, *operand, known)?))
        }
        Unary { op: 1, operand } => {
            Some(format!("(!{})", expr(g, *operand, known)?))
        }
        Ternary { cond, then, else_ } => Some(format!(
            "({} ? {} : {})",
            expr(g, *cond, known)?,
            expr(g, *then, known)?,
            expr(g, *else_, known)?
        )),
        Call { func, args } => {
            let Ident(n) = g.kind(*func) else {
                return None;
            };
            if !known(n) {
                return None; // builtin/appel non compilé → interprété
            }
            let as_: Vec<String> = args
                .iter()
                .map(|a| expr(g, *a, known))
                .collect::<Option<_>>()?;
            Some(format!("{}({})", c_name(n), as_.join(", ")))
        }
        _ => None, // Str, Float, List, Index, FStr…
    }
}
