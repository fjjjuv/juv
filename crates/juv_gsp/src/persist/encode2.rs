//! JUVG1 text encoder — statement arms (split from encode.rs,
//! ≤150-line house rule).
use super::codec::{esc, ids};
use super::encode::oid;
use crate::node::NodeKind;

pub(super) fn encode_stmt(k: &NodeKind) -> String {
    use NodeKind::*;
    match k {
        FnDef { name, params, defaults, star, kw, decorators, body } => {
            let ps: Vec<String> = params.iter().map(|p| esc(p)).collect();
            let ds: Vec<String> = defaults.iter().map(|d| oid(*d)).collect();
            format!(
                "FN|{}|{}|{}|{}|{}|{}|{}",
                esc(name),
                ps.join(","),
                ids(body),
                ds.join(","),
                star.as_deref().map(esc).unwrap_or_else(|| "-".into()),
                ids(decorators),
                kw.as_deref().map(esc).unwrap_or_else(|| "-".into())
            )
        }
        Global(names) => {
            let ns: Vec<String> = names.iter().map(|n| esc(n)).collect();
            format!("GLB|{}", ns.join(","))
        }
        Nonlocal(names) => {
            let ns: Vec<String> = names.iter().map(|n| esc(n)).collect();
            format!("NLC|{}", ns.join(","))
        }
        With { expr, name, body } => {
            let n = name.as_deref().map(esc).unwrap_or_else(|| "~".into());
            format!("WTH|{expr}|{n}|{}", ids(body))
        }
        Spread(e) => format!("SPR|{e}"),
        Kwarg { name, value } => format!("KW|{}|{value}", esc(name)),
        KwSpread(e) => format!("KWS|{e}"),
        Return(e) => format!("RET|{e}"),
        Assign { name, mutable, value } => {
            format!("ASN|{}|{mutable}|{value}", esc(name))
        }
        IndexAssign { target, index, value } => {
            format!("IASN|{target}|{index}|{value}")
        }
        If { arms, else_ } => format!("IF|{}|{}", ids(arms), ids(else_)),
        Arm { cond, body } => format!("ARM|{cond}|{}", ids(body)),
        Match { subject, arms } => format!("MTC|{subject}|{}", ids(arms)),
        MatchArm { pat, guard, body } => {
            format!("MARM|{pat}|{}|{}", oid(*guard), ids(body))
        }
        While { cond, body, else_ } => {
            format!("WH|{cond}|{}|{}", ids(body), ids(else_))
        }
        For { vars, iter, body, else_ } => {
            let vs: Vec<String> = vars.iter().map(|v| esc(v)).collect();
            format!("FOR|{}|{iter}|{}|{}", vs.join(","), ids(body), ids(else_))
        }
        Unpack { names, value } => {
            let ns: Vec<String> = names.iter().map(|n| esc(n)).collect();
            format!("UNP|{}|{value}", ns.join(","))
        }
        MultiAssign { names, mutable, value } => {
            let ns: Vec<String> = names.iter().map(|n| esc(n)).collect();
            format!("MASN|{}|{mutable}|{value}", ns.join(","))
        }
        Seq { body } => format!("SEQ|{}", ids(body)),
        ExprStmt(e) => format!("EXPR|{e}"),
        Break => "BRK".into(),
        Continue => "CONT".into(),
        Pass => "PASS".into(),
        Try { body, excepts, finally_ } => {
            format!("TRY|{}|{}|{}", ids(body), ids(excepts), ids(finally_))
        }
        Xcp { ty, name, body } => {
            let n = name.as_deref().map(esc).unwrap_or_else(|| "~".into());
            format!("XCP|{}|{n}|{}", oid(*ty), ids(body))
        }
        Raise(e) => format!("RSE|{e}"),
        Propagate(e) => format!("PRP|{e}"),
        Yield(e) => format!("YLD|{e}"),
        Import { path, alias } => {
            let al = alias.as_deref().map(esc).unwrap_or_else(|| "~".into());
            format!("IMP|{}|{al}", esc(path))
        }
        FromImport { path, names } => {
            let ns: Vec<String> = names.iter().map(|n| esc(n)).collect();
            format!("FIMP|{}|{}", esc(path), ns.join(","))
        }
        Class { name, base, decorators, body } => {
            let b = base.map(|n| n.to_string()).unwrap_or_else(|| "~".into());
            format!("CLS|{}|{b}|{}|{}", esc(name), ids(body), ids(decorators))
        }
        AttrAssign { obj, name, value } => {
            format!("AAS|{obj}|{}|{value}", esc(name))
        }
        Module(v) => format!("MOD|{}", ids(v)),
        Foreign { lib, name, params, ret } => {
            let ps: Vec<String> = params.iter().map(|p| esc(p)).collect();
            let r = ret.as_deref().map(esc).unwrap_or_else(|| "~".into());
            format!("FRN|{}|{}|{}|{r}", esc(lib), esc(name), ps.join(","))
        }
        ForeignStruct { lib, name, fields } => {
            let ps: Vec<String> = fields
                .iter()
                .map(|(f, t)| format!("{}:{}", esc(f), esc(t)))
                .collect();
            format!("FST|{}|{}|{}", esc(lib), esc(name), ps.join(","))
        }
        Requires(v) => format!("REQ|{}", ids(v)),
        Ensures(v) => format!("ENS|{}", ids(v)),
        State(v) => format!("STA|{}", ids(v)),
        Del { targets } => format!("DEL|{}", ids(targets)),
        _ => unreachable!("encode_stmt: expression kind"),
    }
}
