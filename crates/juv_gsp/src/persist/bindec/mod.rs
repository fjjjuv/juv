//! JUVG2 decoder: bytes → Graph (tags = enum order, cf. binenc).

use super::binio::R;
use crate::Graph;
use std::io::Read;

/// Loads a JUVG2 graph (traces included) from a reader.
pub fn load_bin(r: &mut impl Read) -> std::io::Result<Graph> {
    let mut buf = Vec::new();
    r.read_to_end(&mut buf)?;
    if buf.len() < 5 || &buf[..5] != b"JUVG2" {
        return Err(std::io::Error::new(
            std::io::ErrorKind::InvalidData,
            "not a JUVG2 file",
        ));
    }
    let mut s = R::new(&buf[5..]);
    let mut g = Graph::new();
    let n = s.u64le();
    for _ in 0..n {
        if s.bad {
            break; // corrupt count → stop (avoids infinite loop)
        }
        let line = s.u32le();
        g.restore(decode_kind(&mut s), line);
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
    // I-6 proofs then M6 causal errors — optional sections:
    // a `.gspdb` written before I-6 stops after the traces (eof).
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
    // I-2 learned costs — optional section.
    if !s.eof() && !s.bad {
        for _ in 0..s.u64le() {
            if s.bad {
                break;
            }
            let i = s.vu() as u32;
            *g.costs.entry(i).or_insert(0) += s.u64le();
        }
    }
    // I-4 PPS costs — optional trailing section.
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
    // I-2 proof windows — optional trailing section.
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
            "truncated/corrupt gspdb",
        ));
    }
    Ok(g)
}


mod kind;

use kind::decode_kind;
