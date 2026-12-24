//! JUVG2 encoder: Graph → bytes.
//!
//! Layout: `"JUVG2"` | u64le node_count | nodes (u32le line, u8 tag,
//! fields) | u64le trace_count | per fn: str, u64le, sigs.
//! The u8 tags follow the NodeKind enum order — NEVER renumber.

use super::binio::W;
use crate::Graph;
use std::io::Write;

/// Serializes the graph + traces into JUVG2 binary.
pub fn save_bin(g: &Graph, w: &mut impl Write) -> std::io::Result<()> {
    let mut out = W::new();
    out.buf.extend(b"JUVG2");
    out.u64le(g.len() as u64);
    for i in 0..g.len() {
        let n = g.get(i as u32);
        out.u32le(n.span.line);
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
    // Trailing sections (I-6/M6) — old decoders: truncated = absent.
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
    // I-4 PPS costs — optional trailing section.
    out.u64le(g.capcosts.len() as u64);
    for (imp, (ns, n)) in &g.capcosts {
        out.str(imp);
        out.u64le(*ns);
        out.u64le(*n);
    }
    // I-2 proof windows — optional trailing section.
    out.u64le(g.pwins.len() as u64);
    for ((f, s), (n, m)) in &g.pwins {
        out.str(f);
        out.str(s);
        out.u64le(*n);
        out.u64le(*m);
    }
    w.write_all(&out.buf)
}

/// Serializes into a Vec<u8> (tests).
pub fn to_bytes(g: &Graph) -> Vec<u8> {
    let mut buf = Vec::new();
    save_bin(g, &mut buf).unwrap();
    buf
}


mod encode;

use encode::encode;
