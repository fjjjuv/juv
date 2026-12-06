//! Décodeur JUVG2 : octets → Graph (tags = ordre enum, cf. binenc).

use super::binio::R;
use crate::node::NodeKind;
use crate::Graph;
use std::io::Read;

/// Charge un graphe JUVG2 (traces incluses) depuis un reader.
pub fn load_bin(r: &mut impl Read) -> std::io::Result<Graph> {
    let mut buf = Vec::new();
    r.read_to_end(&mut buf)?;
    if buf.len() < 5 || &buf[..5] != b"JUVG2" {
        return Err(std::io::Error::new(
            std::io::ErrorKind::InvalidData,
            "pas un fichier JUVG2",
        ));
    }
    let mut s = R::new(&buf[5..]);
    let mut g = Graph::new();
    let n = s.u64le();
    for _ in 0..n {
        if s.bad {
            break; // count corrompu → stop (sinon boucle infinie)
        }
        let line = s.u32le();
        g.intern(decode_kind(&mut s), line);
    }
    for _ in 0..s.u64le() {
        if s.bad {
            break;
        }
        let name = s.str();
        for _ in 0..s.vu() {
            if s.bad {
                break;
            }
            g.traces.entry(name.clone()).or_default().insert(s.str());
        }
    }
    // Preuves I-6 puis erreurs causales M6 — sections optionnelles :
    // un `.gspdb` écrit avant I-6 s'arrête après les traces (eof).
    if !s.eof() && !s.bad {
        for _ in 0..s.u64le() {
            if s.bad {
                break;
            }
            let f = s.str();
            let sg = s.str();
            *g.proofs.entry((f, sg)).or_insert(0) += s.u64le();
        }
    }
    if !s.eof() && !s.bad {
        for _ in 0..s.u64le() {
            if s.bad {
                break;
            }
            let f = s.str();
            let sg = s.str();
            let k = s.str();
            *g.errs.entry((f, sg, k)).or_insert(0) += s.u64le();
        }
    }
    // Coûts appris I-2 — section optionnelle.
    if !s.eof() && !s.bad {
        for _ in 0..s.u64le() {
            if s.bad {
                break;
            }
            let i = s.vu() as u32;
            *g.costs.entry(i).or_insert(0) += s.u64le();
        }
    }
    // Coûts PPS I-4 — section optionnelle finale.
    if !s.eof() && !s.bad {
        for _ in 0..s.u64le() {
            if s.bad {
                break;
            }
            let imp = s.str();
            let ns = s.u64le();
            let n = s.u64le();
            let e = g.capcosts.entry(imp).or_insert((0, 0));
            e.0 += ns;
            e.1 += n;
        }
    }
    // Fenêtres de preuves I-2 — section optionnelle finale.
    if !s.eof() && !s.bad {
        for _ in 0..s.u64le() {
            if s.bad {
                break;
            }
            let f = s.str();
            let sg = s.str();
            let n = s.u64le();
            let m = s.u64le();
            g.pwins.insert((f, sg), (n, m));
        }
    }
    if s.bad {
        return Err(std::io::Error::new(
            std::io::ErrorKind::InvalidData,
            "gspdb tronqué/corrompu",
        ));
    }
    Ok(g)
}

fn decode_kind(s: &mut R) -> NodeKind {
    use NodeKind::*;
    match s.u8() {
        0 => Int(s.i64le()),
        1 => Float(s.u64le()),
        2 => Str(s.str()),
        3 => Bool(s.u8() != 0),
        4 => NoneLit,
        5 => Ident(s.str()),
        6 => Call { func: s.id(), args: s.ids() },
        7 => Binary { op: s.u8(), lhs: s.id(), rhs: s.id() },
        8 => Unary { op: s.u8(), operand: s.id() },
        9 => List(s.ids()),
        10 => Index { obj: s.id(), index: s.id() },
        11 => Slice { obj: s.id(), lo: s.oid(), hi: s.oid(), step: s.oid() },
        12 => FStr(s.ids()),
        13 => Dict((0..s.vu()).map(|_| (s.id(), s.id())).collect()),
        14 => Set(s.ids()),
        15 => Assert { cond: s.id(), msg: s.oid() },
        16 => LComp { expr: s.id(), vars: s.strs(), iter: s.id(), cond: s.oid() },
        17 => DComp { k: s.id(), v: s.id(), vars: s.strs(), iter: s.id(), cond: s.oid() },
        18 => SComp { expr: s.id(), vars: s.strs(), iter: s.id(), cond: s.oid() },
        19 => Ternary { cond: s.id(), then: s.id(), else_: s.id() },
        20 => Lambda { params: s.strs(), body: s.id() },
        21 => Attr { obj: s.id(), name: s.str() },
        22 => MethodCall { obj: s.id(), name: s.str(), args: s.ids() },
        23 => CmpChain {
            first: s.id(),
            ops: (0..s.vu()).map(|_| (s.u8(), s.id())).collect(),
        },
        24 => FnDef {
            name: s.str(), params: s.strs(), body: s.ids(),
            defaults: (0..s.vu()).map(|_| s.oid()).collect(),
            star: s.ostr(), decorators: s.ids(), kw: s.ostr(),
        },
        25 => Global(s.strs()),
        26 => With { expr: s.id(), name: s.ostr(), body: s.ids() },
        27 => Spread(s.id()),
        28 => Kwarg { name: s.str(), value: s.id() },
        29 => KwSpread(s.id()),
        30 => Return(s.id()),
        31 => Assign { name: s.str(), mutable: s.u8() != 0, value: s.id() },
        32 => IndexAssign { target: s.id(), index: s.id(), value: s.id() },
        33 => If { arms: s.ids(), else_: s.ids() },
        34 => Arm { cond: s.id(), body: s.ids() },
        35 => Match { subject: s.id(), arms: s.ids() },
        36 => MatchArm { pat: s.id(), guard: s.oid(), body: s.ids() },
        37 => While { cond: s.id(), body: s.ids(), else_: s.ids() },
        38 => For { vars: s.strs(), iter: s.id(), body: s.ids(), else_: s.ids() },
        39 => Unpack { names: s.strs(), value: s.id() },
        40 => MultiAssign { names: s.strs(), mutable: s.u8() != 0, value: s.id() },
        41 => Seq { body: s.ids() },
        42 => ExprStmt(s.id()),
        43 => Break,
        44 => Continue,
        45 => Pass,
        46 => Try { body: s.ids(), excepts: s.ids(), finally_: s.ids() },
        47 => Xcp { ty: s.oid(), name: s.ostr(), body: s.ids() },
        48 => Raise(s.id()),
        49 => Propagate(s.id()),
        50 => Yield(s.id()),
        51 => Import { path: s.str(), alias: s.ostr() },
        52 => FromImport { path: s.str(), names: s.strs() },
        53 => Class {
            name: s.str(), base: s.oid(),
            decorators: s.ids(), body: s.ids(),
        },
        54 => AttrAssign { obj: s.id(), name: s.str(), value: s.id() },
        55 => Module(s.ids()),
        56 => Foreign {
            lib: s.str(), name: s.str(), params: s.strs(),
            ret: s.ostr(),
        },
        60 => {
            let (lib, name) = (s.str(), s.str());
            let (fs, ts) = (s.strs(), s.strs());
            if fs.len() != ts.len() {
                s.bad = true;
            }
            ForeignStruct {
                lib, name,
                fields: fs.into_iter().zip(ts).collect(),
            }
        }
        57 => Requires(s.ids()),
        58 => Ensures(s.ids()),
        59 => State(s.ids()),
        _ => {
            s.bad = true;
            NoneLit
        }
    }
}
