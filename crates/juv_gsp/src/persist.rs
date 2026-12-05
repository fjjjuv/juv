//! Persistance du GSP sur disque — format texte échappé, zéro dépendance.
//!
//! Chaque ligne : `id | line | TAG | champs`.
//! NodeIds : `,`-séparés ; strings : `\n` → `\\n`, `|` → `\\|`, `\\` → `\\\\`.
//! C'est la pierre angulaire de la "compilation incrémentale totale" :
//! le graphe survit entre les sessions (REPL save/load, cache futur).

mod bindec;
mod binenc;
mod binio;
mod codec;
mod decode;

pub use bindec::load_bin;
pub use binenc::{save_bin, to_bytes};
pub use decode::load;

use crate::node::{NodeId, NodeKind};
use crate::Graph;
use codec::{esc, ids};
use std::io::Write;

/// Sauvegarde le graphe dans un writer (par ordre de NodeId).
/// Les traces d'exécution (M4) suivent en records `TRC|fn|sig`.
pub fn save(g: &Graph, w: &mut impl Write) -> std::io::Result<()> {
    writeln!(w, "JUVG1")?;
    for i in 0..g.len() {
        let n = g.get(i as NodeId);
        writeln!(w, "{i}|{}|{}", n.line, encode(&n.kind))?;
    }
    for (name, sigs) in &g.traces {
        for s in sigs {
            writeln!(w, "TRC|{}|{}", esc(name), esc(s))?;
        }
    }
    Ok(())
}

/// Sérialise un graphe en string (debug/tests).
pub fn to_string(g: &Graph) -> String {
    let mut buf = Vec::new();
    save(g, &mut buf).unwrap();
    String::from_utf8(buf).unwrap_or_default()
}

/// Option<NodeId> → "~" si absent (borne de slice omise).
fn oid(o: Option<NodeId>) -> String {
    o.map(|i| i.to_string()).unwrap_or_else(|| "~".into())
}

fn encode(k: &NodeKind) -> String {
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
    }
}
