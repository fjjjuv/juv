//! Encodeur JUVG2 : Graph → octets.
//!
//! Layout : `"JUVG2"` | u64le nb_nœuds | nœuds (u32le line, u8 tag,
//! champs) | u64le nb_traces | par fn : str, u64le, sigs.
//! Les tags u8 suivent l'ordre de l'enum NodeKind — JAMAIS renuméroter.

use super::binio::W;
use crate::node::NodeKind;
use crate::Graph;
use std::io::Write;

/// Sérialise le graphe + traces en JUVG2 binaire.
pub fn save_bin(g: &Graph, w: &mut impl Write) -> std::io::Result<()> {
    let mut out = W::new();
    out.buf.extend(b"JUVG2");
    out.u64le(g.len() as u64);
    for i in 0..g.len() {
        let n = g.get(i as u32);
        out.u32le(n.line);
        encode(&mut out, &n.kind);
    }
    out.u64le(g.traces.len() as u64);
    for (name, sigs) in &g.traces {
        out.str(name);
        out.vu(sigs.len() as u64);
        for s in sigs {
            out.str(s);
        }
    }
    // Sections finales (I-6/M6) — vieux décodeurs : tronqués = absents.
    out.u64le(g.proofs.len() as u64);
    for ((f, s), n) in &g.proofs {
        out.str(f);
        out.str(s);
        out.u64le(*n);
    }
    out.u64le(g.errs.len() as u64);
    for ((f, s, k), n) in &g.errs {
        out.str(f);
        out.str(s);
        out.str(k);
        out.u64le(*n);
    }
    out.u64le(g.costs.len() as u64);
    for (i, n) in &g.costs {
        out.vu(*i as u64);
        out.u64le(*n);
    }
    // Coûts PPS I-4 — section optionnelle finale.
    out.u64le(g.capcosts.len() as u64);
    for (imp, (ns, n)) in &g.capcosts {
        out.str(imp);
        out.u64le(*ns);
        out.u64le(*n);
    }
    // Fenêtres de preuves I-2 — section optionnelle finale.
    out.u64le(g.pwins.len() as u64);
    for ((f, s), (n, m)) in &g.pwins {
        out.str(f);
        out.str(s);
        out.u64le(*n);
        out.u64le(*m);
    }
    w.write_all(&out.buf)
}

/// Sérialise en Vec<u8> (tests).
pub fn to_bytes(g: &Graph) -> Vec<u8> {
    let mut buf = Vec::new();
    save_bin(g, &mut buf).unwrap();
    buf
}

fn encode(w: &mut W, k: &NodeKind) {
    use NodeKind::*;
    match k {
        Int(v) => { w.u8(0); w.i64le(*v); }
        Float(b) => { w.u8(1); w.u64le(*b); }
        Str(s) => { w.u8(2); w.str(s); }
        Bool(b) => { w.u8(3); w.u8(*b as u8); }
        NoneLit => w.u8(4),
        Ident(n) => { w.u8(5); w.str(n); }
        Call { func, args } => { w.u8(6); w.id(*func); w.ids(args); }
        Binary { op, lhs, rhs } => { w.u8(7); w.u8(*op); w.id(*lhs); w.id(*rhs); }
        Unary { op, operand } => { w.u8(8); w.u8(*op); w.id(*operand); }
        List(v) => { w.u8(9); w.ids(v); }
        Index { obj, index } => { w.u8(10); w.id(*obj); w.id(*index); }
        Slice { obj, lo, hi, step } => {
            w.u8(11); w.id(*obj); w.oid(*lo); w.oid(*hi); w.oid(*step);
        }
        FStr(v) => { w.u8(12); w.ids(v); }
        Dict(pairs) => {
            w.u8(13); w.vu(pairs.len() as u64);
            for (a, b) in pairs { w.id(*a); w.id(*b); }
        }
        Set(xs) => { w.u8(14); w.ids(xs); }
        Assert { cond, msg } => { w.u8(15); w.id(*cond); w.oid(*msg); }
        LComp { expr, vars, iter, cond } => {
            w.u8(16); w.id(*expr); w.strs(vars); w.id(*iter); w.oid(*cond);
        }
        DComp { k, v, vars, iter, cond } => {
            w.u8(17); w.id(*k); w.id(*v); w.strs(vars); w.id(*iter); w.oid(*cond);
        }
        SComp { expr, vars, iter, cond } => {
            w.u8(18); w.id(*expr); w.strs(vars); w.id(*iter); w.oid(*cond);
        }
        Ternary { cond, then, else_ } => {
            w.u8(19); w.id(*cond); w.id(*then); w.id(*else_);
        }
        Lambda { params, body } => { w.u8(20); w.strs(params); w.id(*body); }
        Attr { obj, name } => { w.u8(21); w.id(*obj); w.str(name); }
        MethodCall { obj, name, args } => {
            w.u8(22); w.id(*obj); w.str(name); w.ids(args);
        }
        CmpChain { first, ops } => {
            w.u8(23); w.id(*first); w.vu(ops.len() as u64);
            for (o, r) in ops { w.u8(*o); w.id(*r); }
        }
        FnDef { name, params, defaults, star, kw, decorators, body } => {
            w.u8(24); w.str(name); w.strs(params); w.ids(body);
            w.vu(defaults.len() as u64);
            for d in defaults { w.oid(*d); }
            w.ostr(star.as_deref()); w.ids(decorators); w.ostr(kw.as_deref());
        }
        Global(ns) => { w.u8(25); w.strs(ns); }
        With { expr, name, body } => {
            w.u8(26); w.id(*expr); w.ostr(name.as_deref()); w.ids(body);
        }
        Spread(e) => { w.u8(27); w.id(*e); }
        Kwarg { name, value } => { w.u8(28); w.str(name); w.id(*value); }
        KwSpread(e) => { w.u8(29); w.id(*e); }
        Return(e) => { w.u8(30); w.id(*e); }
        Assign { name, mutable, value } => {
            w.u8(31); w.str(name); w.u8(*mutable as u8); w.id(*value);
        }
        IndexAssign { target, index, value } => {
            w.u8(32); w.id(*target); w.id(*index); w.id(*value);
        }
        If { arms, else_ } => { w.u8(33); w.ids(arms); w.ids(else_); }
        Arm { cond, body } => { w.u8(34); w.id(*cond); w.ids(body); }
        Match { subject, arms } => { w.u8(35); w.id(*subject); w.ids(arms); }
        MatchArm { pat, guard, body } => {
            w.u8(36); w.id(*pat); w.oid(*guard); w.ids(body);
        }
        While { cond, body, else_ } => {
            w.u8(37); w.id(*cond); w.ids(body); w.ids(else_);
        }
        For { vars, iter, body, else_ } => {
            w.u8(38); w.strs(vars); w.id(*iter); w.ids(body); w.ids(else_);
        }
        Unpack { names, value } => { w.u8(39); w.strs(names); w.id(*value); }
        MultiAssign { names, mutable, value } => {
            w.u8(40); w.strs(names); w.u8(*mutable as u8); w.id(*value);
        }
        Seq { body } => { w.u8(41); w.ids(body); }
        ExprStmt(e) => { w.u8(42); w.id(*e); }
        Break => w.u8(43),
        Continue => w.u8(44),
        Pass => w.u8(45),
        Try { body, excepts, finally_ } => {
            w.u8(46); w.ids(body); w.ids(excepts); w.ids(finally_);
        }
        Xcp { ty, name, body } => {
            w.u8(47); w.oid(*ty); w.ostr(name.as_deref()); w.ids(body);
        }
        Raise(e) => { w.u8(48); w.id(*e); }
        Propagate(e) => { w.u8(49); w.id(*e); }
        Yield(e) => { w.u8(50); w.id(*e); }
        Import { path, alias } => {
            w.u8(51); w.str(path); w.ostr(alias.as_deref());
        }
        FromImport { path, names } => { w.u8(52); w.str(path); w.strs(names); }
        Class { name, base, decorators, body } => {
            w.u8(53); w.str(name); w.oid(*base); w.ids(decorators); w.ids(body);
        }
        AttrAssign { obj, name, value } => {
            w.u8(54); w.id(*obj); w.str(name); w.id(*value);
        }
        Module(v) => { w.u8(55); w.ids(v); }
        Foreign { lib, name, params, ret } => {
            w.u8(56); w.str(lib); w.str(name); w.strs(params);
            w.ostr(ret.as_deref());
        }
        ForeignStruct { lib, name, fields } => {
            w.u8(60); w.str(lib); w.str(name);
            let (fs, ts): (Vec<_>, Vec<_>) =
                fields.iter().cloned().unzip();
            w.strs(&fs); w.strs(&ts);
        }
        Requires(v) => { w.u8(57); w.ids(v); }
        Ensures(v) => { w.u8(58); w.ids(v); }
        State(v) => { w.u8(59); w.ids(v); }
    }
}
