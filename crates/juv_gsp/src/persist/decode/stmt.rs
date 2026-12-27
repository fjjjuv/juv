//! Statement tags → NodeKind (split from decode/mod.rs).

use super::onum;
use crate::node::NodeKind;
use crate::node::NodeKind::*;
use crate::persist::codec::{unesc, unids};

pub(super) fn kind(f: &[&str]) -> NodeKind {
    let num = |i: usize| -> u32 { f.get(i).and_then(|x| x.parse().ok()).unwrap_or(0) };
    let fld = |i: usize| f.get(i).copied().unwrap_or("");
    match f.first().copied().unwrap_or("") {
        "FN" => FnDef {
            name: unesc(fld(1)),
            params: fld(2).split(',')
                .filter(|x| !x.is_empty()).map(unesc).collect(),
            body: unids(fld(3)),
            defaults: fld(4).split(',')
                .filter(|x| !x.is_empty()).map(onum).collect(),
            star: match fld(5) {
                "-" | "" => None,
                s => Some(unesc(s)),
            },
            decorators: unids(fld(6)),
            kw: match fld(7) {
                "-" | "" => None,
                s => Some(unesc(s)),
            },
        },
        "GLB" => Global(
            fld(1).split(',').filter(|x| !x.is_empty()).map(unesc).collect(),
        ),
        "NLC" => Nonlocal(
            fld(1).split(',').filter(|x| !x.is_empty()).map(unesc).collect(),
        ),
        "WTH" => With {
            expr: num(1),
            name: if fld(2) == "~" { None } else { Some(unesc(fld(2))) },
            body: unids(fld(3)),
        },
        "SPR" => Spread(num(1)),
        "KW" => Kwarg { name: unesc(fld(1)), value: num(2) },
        "KWS" => KwSpread(num(1)),
        "RET" => Return(num(1)),
        "ASN" => Assign {
            name: unesc(fld(1)),
            mutable: fld(2) == "true",
            value: num(3),
        },
        "IASN" => IndexAssign { target: num(1), index: num(2), value: num(3) },
        "IF" => If { arms: unids(fld(1)), else_: unids(fld(2)) },
        "ARM" => Arm { cond: num(1), body: unids(fld(2)) },
        "MTC" => Match { subject: num(1), arms: unids(fld(2)) },
        "MARM" => MatchArm {
            pat: num(1),
            guard: onum(fld(2)),
            body: unids(fld(3)),
        },
        "WH" => While { cond: num(1), body: unids(fld(2)), else_: unids(fld(3)) },
        "FOR" => For {
            vars: fld(1).split(',')
                .filter(|x| !x.is_empty()).map(unesc).collect(),
            iter: num(2),
            body: unids(fld(3)),
            else_: unids(fld(4)),
        },
        "UNP" => Unpack {
            names: fld(1).split(',')
                .filter(|x| !x.is_empty()).map(unesc).collect(),
            value: num(2),
        },
        "MASN" => MultiAssign {
            names: fld(1).split(',')
                .filter(|x| !x.is_empty()).map(unesc).collect(),
            mutable: fld(2) == "true",
            value: num(3),
        },
        "DEL" => Del { targets: unids(fld(1)) },
        "SEQ" => Seq { body: unids(fld(1)) },
        "EXPR" => ExprStmt(num(1)),
        "BRK" => Break,
        "CONT" => Continue,
        "PASS" => Pass,
        "TRY" => Try {
            body: unids(fld(1)),
            excepts: unids(fld(2)),
            finally_: unids(fld(3)),
        },
        "XCP" => Xcp {
            ty: onum(fld(1)),
            name: if fld(2) == "~" { None } else { Some(unesc(fld(2))) },
            body: unids(fld(3)),
        },
        "RSE" => Raise(num(1)),
        "PRP" => Propagate(num(1)),
        "YLD" => Yield(num(1)),
        "IMP" => Import {
            path: unesc(fld(1)),
            alias: if fld(2) == "~" { None } else { Some(unesc(fld(2))) },
        },
        "FIMP" => FromImport {
            path: unesc(fld(1)),
            names: fld(2).split(',').filter(|s| !s.is_empty()).map(unesc).collect(),
        },
        "CLS" => Class {
            name: unesc(fld(1)),
            base: if fld(2) == "~" { None } else { Some(num(2)) },
            body: unids(fld(3)),
            decorators: unids(fld(4)),
        },
        "AAS" => AttrAssign {
            obj: num(1),
            name: unesc(fld(2)),
            value: num(3),
        },
        "MOD" => Module(unids(fld(1))),
        "FST" => ForeignStruct {
            lib: unesc(fld(1)),
            name: unesc(fld(2)),
            fields: fld(3)
                .split(',')
                .filter(|x| !x.is_empty())
                .map(|p| {
                    let (f, t) = p.split_once(':').unwrap_or((p, ""));
                    (unesc(f), unesc(t))
                })
                .collect(),
        },
        "REQ" => Requires(unids(fld(1))),
        "ENS" => Ensures(unids(fld(1))),
        "STA" => State(unids(fld(1))),
        "FRN" => Foreign {
            lib: unesc(fld(1)),
            name: unesc(fld(2)),
            params: fld(3).split(',')
                .filter(|x| !x.is_empty()).map(unesc).collect(),
            ret: if fld(4) == "~" { None } else { Some(unesc(fld(4))) },
        },
        other => panic!("unknown tag '{other}'"),
    }
}
