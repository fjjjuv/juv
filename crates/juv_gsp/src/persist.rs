//! GSP persistence on disk — escaped text format, zero deps.
//!
//! Each line: `id | line | TAG | fields`.
//! NodeIds: `,`-separated; strings: `\n` → `\\n`, `|` → `\\|`, `\\` → `\\\\`.
//! This is the cornerstone of "total incremental compilation":
//! the graph survives across sessions (REPL save/load, future cache).

mod bindec;
mod binenc;
mod binio;
mod codec;
mod decode;
mod encode;
mod encode2;

pub use bindec::load_bin;
pub use binenc::{save_bin, to_bytes};
pub use decode::load;

use crate::node::NodeId;
use crate::Graph;
use codec::esc;
use encode::encode;
use std::io::Write;

/// Saves the graph to a writer (in NodeId order).
/// Execution traces (M4) follow as `TRC|fn|sig` records.
pub fn save(g: &Graph, w: &mut impl Write) -> std::io::Result<()> {
    writeln!(w, "JUVG1")?;
    for i in 0..g.len() {
        let n = g.get(i as NodeId);
        writeln!(w, "{i}|{}|{}", n.span.line, encode(&n.kind))?;
    }
    for (name, sigs) in &g.traces {
        for s in sigs {
            writeln!(w, "TRC|{}|{}", esc(name), esc(s))?;
        }
    }
    for ((f, s), n) in &g.proofs {
        writeln!(w, "PRF|{}|{}|{}", esc(f), esc(s), n)?;
    }
    // Proof windows (I-2): `PRW|fn|sig|n|mask` — the last 64
    // calls (bit=1 success) bounded by a sliding window.
    for ((f, s), (n, m)) in &g.pwins {
        writeln!(w, "PRW|{}|{}|{}|{}", esc(f), esc(s), n, m)?;
    }
    for ((f, s, k), n) in &g.errs {
        writeln!(w, "ERR|{}|{}|{}|{}", esc(f), esc(s), esc(k), n)?;
    }
    for (i, n) in &g.costs {
        writeln!(w, "CST|{}|{}", i, n)?;
    }
    for (imp, (ns, n)) in &g.capcosts {
        writeln!(w, "CPC|{}|{}|{}", esc(imp), ns, n)?;
    }
    Ok(())
}

/// Serializes a graph to a string (debug/tests).
pub fn to_string(g: &Graph) -> String {
    let mut buf = Vec::new();
    save(g, &mut buf).unwrap();
    String::from_utf8(buf).unwrap_or_default()
}
