//! Helpers d'encodage/décodage partagés du format JUVG1.

use crate::node::NodeId;

/// Échappe `\`, `|`, `\n` pour le format texte.
pub fn esc(s: &str) -> String {
    s.replace('\\', "\\\\").replace('|', "\\|").replace('\n', "\\n")
}

/// Inverse de `esc`.
pub fn unesc(s: &str) -> String {
    let mut out = String::new();
    let mut it = s.chars();
    while let Some(c) = it.next() {
        if c == '\\' {
            match it.next() {
                Some('n') => out.push('\n'),
                Some('|') => out.push('|'),
                Some(other) => out.push(other),
                None => {}
            }
        } else {
            out.push(c);
        }
    }
    out
}

/// `Vec<NodeId>` → "1,2,3".
pub fn ids(v: &[NodeId]) -> String {
    v.iter().map(|i| i.to_string()).collect::<Vec<_>>().join(",")
}

/// "1,2,3" → `Vec<NodeId>` (tolérant : ignore les non-nombres).
pub fn unids(s: &str) -> Vec<NodeId> {
    if s.is_empty() {
        return Vec::new();
    }
    s.split(',').filter_map(|x| x.parse().ok()).collect()
}
