//! Décodage du format JUVG1 : texte → Graph.

use super::codec::{unesc, unids};
use crate::node::NodeKind;
use crate::Graph;
use std::io::BufRead;

/// Recharge un graphe sauvegardé par `save`.
pub fn load(r: &mut impl BufRead) -> std::io::Result<Graph> {
    let mut g = Graph::new();
    let mut first = String::new();
    if r.read_line(&mut first)? == 0 || first.trim() != "JUVG1" {
        return Err(std::io::Error::new(
            std::io::ErrorKind::InvalidData,
            "pas un fichier JUVG1",
        ));
    }
    for line in r.lines() {
        let line = line?;
        if line.trim().is_empty() {
            continue;
        }
        // Records de traces (M4) : `TRC|fn|sig` — métadonnées du graphe
        if let Some(rest) = line.strip_prefix("TRC|") {
            let mut it = rest.splitn(2, '|');
            let name = unesc(it.next().unwrap_or(""));
            let sig = unesc(it.next().unwrap_or(""));
            g.traces.entry(name).or_default().insert(sig);
            continue;
        }
        // Preuves (I-6) : `PRF|fn|sig|n` — appels réussis comptés.
        if let Some(rest) = line.strip_prefix("PRF|") {
            let mut it = rest.splitn(3, '|');
            let f = unesc(it.next().unwrap_or(""));
            let s = unesc(it.next().unwrap_or(""));
            let n: u64 = it.next().unwrap_or("0").parse().unwrap_or(0);
            *g.proofs.entry((f, s)).or_insert(0) += n;
            continue;
        }
        // Fenêtres de preuves (I-2) : `PRW|fn|sig|n|masque` — les
        // événements récents décalent les anciens à la merge.
        if let Some(rest) = line.strip_prefix("PRW|") {
            let mut it = rest.splitn(4, '|');
            let f = unesc(it.next().unwrap_or(""));
            let s = unesc(it.next().unwrap_or(""));
            let n: u64 = it.next().unwrap_or("0").parse().unwrap_or(0);
            let m: u64 = it.next().unwrap_or("0").parse().unwrap_or(0);
            g.pwins.insert((f, s), (n, m));
            continue;
        }
        // Erreurs causales (M6) : `ERR|fn|sig|genre|n`.
        if let Some(rest) = line.strip_prefix("ERR|") {
            let mut it = rest.splitn(4, '|');
            let f = unesc(it.next().unwrap_or(""));
            let s = unesc(it.next().unwrap_or(""));
            let k = unesc(it.next().unwrap_or(""));
            let n: u64 = it.next().unwrap_or("0").parse().unwrap_or(0);
            *g.errs.entry((f, s, k)).or_insert(0) += n;
            continue;
        }
        // Coûts appris (I-2) : `CST|nodeid|n` — évals par nœud.
        if let Some(rest) = line.strip_prefix("CST|") {
            let mut it = rest.splitn(2, '|');
            let i: u32 = it.next().unwrap_or("0").parse().unwrap_or(0);
            let n: u64 = it.next().unwrap_or("0").parse().unwrap_or(0);
            *g.costs.entry(i).or_insert(0) += n;
            continue;
        }
        // Coûts PPS (I-4) : `CPC|impl|ns|n` — appels mesurés.
        if let Some(rest) = line.strip_prefix("CPC|") {
            let mut it = rest.splitn(3, '|');
            let imp = unesc(it.next().unwrap_or(""));
            let ns: u64 = it.next().unwrap_or("0").parse().unwrap_or(0);
            let n: u64 = it.next().unwrap_or("0").parse().unwrap_or(0);
            let e = g.capcosts.entry(imp).or_insert((0, 0));
            e.0 += ns;
            e.1 += n;
            continue;
        }
        let mut parts = line.splitn(3, '|');
        parts.next(); // id implicite = ordre
        let node_line: u32 = parts.next().unwrap_or("0").parse().unwrap_or(0);
        g.intern(decode_kind(parts.next().unwrap_or("")), node_line);
    }
    Ok(g)
}

/// "~" → None, sinon u32 (borne de slice).
fn onum(s: &str) -> Option<u32> {
    if s == "~" {
        None
    } else {
        s.parse().ok()
    }
}

fn decode_kind(s: &str) -> NodeKind {
    use NodeKind::*;
    let f: Vec<&str> = s.split('|').collect();
    // num → u32 (NodeId), num64 → i64 (valeurs signées/flottantes)
    let num = |i: usize| -> u32 { f.get(i).and_then(|x| x.parse().ok()).unwrap_or(0) };
    let num64 = |i: usize| -> i64 { f.get(i).and_then(|x| x.parse().ok()).unwrap_or(0) };
    let fld = |i: usize| f.get(i).copied().unwrap_or("");
    match f.first().copied().unwrap_or("") {
        "INT" => Int(num64(1)),
        "FLT" => Float(num64(1) as u64),
        "STR" => Str(unesc(fld(1))),
        "BL" => Bool(fld(1) == "true"),
        "NIL" => NoneLit,
        "ID" => Ident(unesc(fld(1))),
        "CALL" => Call { func: num(1), args: unids(fld(2)) },
        "BIN" => Binary { op: num(1) as u8, lhs: num(2), rhs: num(3) },
        "UN" => Unary { op: num(1) as u8, operand: num(2) },
        "LST" => List(unids(fld(1))),
        "IDX" => Index { obj: num(1), index: num(2) },
        "SLC" => Slice {
            obj: num(1),
            lo: onum(fld(2)),
            hi: onum(fld(3)),
            step: onum(fld(4)),
        },
        "FSTR" => FStr(unids(fld(1))),
        "DCT" => Dict(
            unids(fld(1))
                .into_iter()
                .zip(unids(fld(2)))
                .collect(),
        ),
        "SET" => Set(unids(fld(1))),
        "ASS" => Assert { cond: num(1), msg: onum(fld(2)) },
        "LCP" => LComp {
            expr: num(1),
            vars: fld(2).split(',')
                .filter(|x| !x.is_empty()).map(unesc).collect(),
            iter: num(3),
            cond: onum(fld(4)),
        },
        "DCP" => DComp {
            k: num(1),
            v: num(2),
            vars: fld(3).split(',')
                .filter(|x| !x.is_empty()).map(unesc).collect(),
            iter: num(4),
            cond: onum(fld(5)),
        },
        "SCP" => SComp {
            expr: num(1),
            vars: fld(2).split(',')
                .filter(|x| !x.is_empty()).map(unesc).collect(),
            iter: num(3),
            cond: onum(fld(4)),
        },
        "TER" => Ternary { cond: num(1), then: num(2), else_: num(3) },
        "LAM" => Lambda {
            params: fld(1).split(',')
                .filter(|x| !x.is_empty()).map(unesc).collect(),
            body: num(2),
        },
        "ATTR" => Attr { obj: num(1), name: unesc(fld(2)) },
        "MCALL" => MethodCall { obj: num(1), name: unesc(fld(2)), args: unids(fld(3)) },
        "CHN" => CmpChain {
            first: num(1),
            ops: fld(2).split(',')
                .filter(|x| !x.is_empty())
                .filter_map(|x| x.parse::<u8>().ok())
                .zip(unids(fld(3)))
                .collect(),
        },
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
        other => panic!("tag inconnu '{other}'"),
    }
}
