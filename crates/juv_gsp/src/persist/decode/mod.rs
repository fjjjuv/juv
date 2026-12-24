//! JUVG1 format decoding: text → Graph.

use super::codec::unesc;
use crate::node::NodeKind;
use crate::Graph;
use std::io::BufRead;

/// Reloads a graph saved by `save`.
pub fn load(r: &mut impl BufRead) -> std::io::Result<Graph> {
    let mut g = Graph::new();
    let mut first = String::new();
    if r.read_line(&mut first)? == 0 || first.trim() != "JUVG1" {
        return Err(std::io::Error::new(
            std::io::ErrorKind::InvalidData,
            "not a JUVG1 file",
        ));
    }
    for line in r.lines() {
        let line = line?;
        if line.trim().is_empty() {
            continue;
        }
        // Trace records (M4): `TRC|fn|sig` — graph metadata
        if let Some(rest) = line.strip_prefix("TRC|") {
            let mut it = rest.splitn(2, '|');
            let name = unesc(it.next().unwrap_or(""));
            let sig = unesc(it.next().unwrap_or(""));
            g.traces.entry(name).or_default().insert(sig);
            continue;
        }
        // Proofs (I-6): `PRF|fn|sig|n` — successful calls counted.
        if let Some(rest) = line.strip_prefix("PRF|") {
            let mut it = rest.splitn(3, '|');
            let f = unesc(it.next().unwrap_or(""));
            let s = unesc(it.next().unwrap_or(""));
            let n: u64 = it.next().unwrap_or("0").parse().unwrap_or(0);
            *g.proofs.entry((f, s)).or_insert(0) += n;
            continue;
        }
        // Proof windows (I-2): `PRW|fn|sig|n|mask` — recent
        // events evict old ones on merge.
        if let Some(rest) = line.strip_prefix("PRW|") {
            let mut it = rest.splitn(4, '|');
            let f = unesc(it.next().unwrap_or(""));
            let s = unesc(it.next().unwrap_or(""));
            let n: u64 = it.next().unwrap_or("0").parse().unwrap_or(0);
            let m: u64 = it.next().unwrap_or("0").parse().unwrap_or(0);
            g.pwins.insert((f, s), (n, m));
            continue;
        }
        // Causal errors (M6): `ERR|fn|sig|kind|n`.
        if let Some(rest) = line.strip_prefix("ERR|") {
            let mut it = rest.splitn(4, '|');
            let f = unesc(it.next().unwrap_or(""));
            let s = unesc(it.next().unwrap_or(""));
            let k = unesc(it.next().unwrap_or(""));
            let n: u64 = it.next().unwrap_or("0").parse().unwrap_or(0);
            *g.errs.entry((f, s, k)).or_insert(0) += n;
            continue;
        }
        // Learned costs (I-2): `CST|nodeid|n` — evals per node.
        if let Some(rest) = line.strip_prefix("CST|") {
            let mut it = rest.splitn(2, '|');
            let i: u32 = it.next().unwrap_or("0").parse().unwrap_or(0);
            let n: u64 = it.next().unwrap_or("0").parse().unwrap_or(0);
            *g.costs.entry(i).or_insert(0) += n;
            continue;
        }
        // PPS costs (I-4): `CPC|impl|ns|n` — measured calls.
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
        parts.next(); // implicit id = order
        let node_line: u32 = parts.next().unwrap_or("0").parse().unwrap_or(0);
        g.restore(decode_kind(parts.next().unwrap_or("")), node_line);
    }
    Ok(g)
}

/// "~" → None, else u32 (slice bound).
fn onum(s: &str) -> Option<u32> {
    if s == "~" {
        None
    } else {
        s.parse().ok()
    }
}

mod expr;
mod stmt;

/// Tag → NodeKind. Expr tags first (returns None → stmt table).
fn decode_kind(s: &str) -> NodeKind {
    let f: Vec<&str> = s.split('|').collect();
    expr::kind(&f).unwrap_or_else(|| stmt::kind(&f))
}
