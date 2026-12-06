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
mod encode;

pub use bindec::load_bin;
pub use binenc::{save_bin, to_bytes};
pub use decode::load;

use crate::node::NodeId;
use crate::Graph;
use codec::esc;
use encode::encode;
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
    for ((f, s), n) in &g.proofs {
        writeln!(w, "PRF|{}|{}|{}", esc(f), esc(s), n)?;
    }
    // Fenêtres de preuves (I-2) : `PRW|fn|sig|n|masque` — les 64
    // derniers appels (bit=1 succès) bornés par fenêtre glissante.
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

/// Sérialise un graphe en string (debug/tests).
pub fn to_string(g: &Graph) -> String {
    let mut buf = Vec::new();
    save(g, &mut buf).unwrap();
    String::from_utf8(buf).unwrap_or_default()
}

