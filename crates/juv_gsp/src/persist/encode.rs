//! JUVG1 text encoder: NodeKind → `TAG|fields` line.
use super::codec::{esc, ids};
use crate::node::{NodeId, NodeKind};

/// Option<NodeId> → "~" when absent (omitted slice bound).
pub(super) fn oid(o: Option<NodeId>) -> String {
    o.map(|i| i.to_string()).unwrap_or_else(|| "~".into())
}
pub(super) fn encode(k: &NodeKind) -> String {
    use NodeKind::*;
    match k {
        Int(v) => format!("INT|{v}"),
        Float(b) => format!("FLT|{b}"),
        Str(s) => format!("STR|{}", esc(s)),
        Bool(b) => format!("BL|{b}"),
        NoneLit => "NIL".into(),
        Ident(n) => format!("ID|{}", esc(n)),
        Call { func, args } => format!("CALL|{func}|{}", ids(args)),
        Binary { op, lhs, rhs } => format!("BIN|{op}|{lhs}|{rhs}"),
        Unary { op, operand } => format!("UN|{op}|{operand}"),
        List(v) => format!("LST|{}", ids(v)),
        Index { obj, index } => format!("IDX|{obj}|{index}"),
        Slice { obj, lo, hi, step } => {
            format!("SLC|{obj}|{}|{}|{}", oid(*lo), oid(*hi), oid(*step))
        }
        FStr(v) => format!("FSTR|{}", ids(v)),
        Dict(pairs) => {
            let ks: Vec<String> = pairs.iter().map(|p| p.0.to_string()).collect();
            let vs: Vec<String> = pairs.iter().map(|p| p.1.to_string()).collect();
            format!("DCT|{}|{}", ks.join(","), vs.join(","))
        }
        Set(xs) => format!("SET|{}", ids(xs)),
        Assert { cond, msg } => format!("ASS|{cond}|{}", oid(*msg)),
        LComp { expr, vars, iter, cond } => {
            let vs: Vec<String> = vars.iter().map(|v| esc(v)).collect();
            format!("LCP|{expr}|{}|{iter}|{}", vs.join(","), oid(*cond))
        }
        DComp { k, v, vars, iter, cond } => {
            let vs: Vec<String> = vars.iter().map(|v| esc(v)).collect();
            format!("DCP|{k}|{v}|{}|{iter}|{}", vs.join(","), oid(*cond))
        }
        SComp { expr, vars, iter, cond } => {
            let vs: Vec<String> = vars.iter().map(|v| esc(v)).collect();
            format!("SCP|{expr}|{}|{iter}|{}", vs.join(","), oid(*cond))
        }
        Ternary { cond, then, else_ } => format!("TER|{cond}|{then}|{else_}"),
        Lambda { params, body } => {
            let ps: Vec<String> = params.iter().map(|p| esc(p)).collect();
            format!("LAM|{}|{body}", ps.join(","))
        }
        Attr { obj, name } => format!("ATTR|{obj}|{}", esc(name)),
        MethodCall { obj, name, args } => {
            format!("MCALL|{obj}|{}|{}", esc(name), ids(args))
        }
        CmpChain { first, ops } => {
            let os: Vec<String> = ops.iter().map(|(o, _)| o.to_string()).collect();
            let rs: Vec<String> = ops.iter().map(|(_, r)| r.to_string()).collect();
            format!("CHN|{first}|{}|{}", os.join(","), rs.join(","))
        }
        k2 => super::encode2::encode_stmt(k2),
    }
}
