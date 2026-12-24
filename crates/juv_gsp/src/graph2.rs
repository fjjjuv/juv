//! Graph utilities: metrics + trace merging (split from
//! `graph.rs` — the ≤150-line house rule).

use crate::Graph;

impl Graph {
    /// Dedup ratio: 1.0 = no duplicates removed.
    /// >1 = the graph compressed the program.
    pub fn dedup_ratio(&self, inserted: usize) -> f64 {
        if self.is_empty() {
            1.0
        } else {
            inserted as f64 / self.len() as f64
        }
    }

    /// Proof rings: `src` (newest) concatenated AFTER the events
    /// already kept — the mask keeps the last 64 in order
    /// (new events evict old ones).
    pub fn merge_pwin(
        &mut self,
        src: &std::collections::BTreeMap<(String, String), (u64, u64)>,
    ) {
        for (k, &(nn, nm)) in src {
            let e = self.pwins.entry(k.clone()).or_default();
            let keep = nn.min(64);
            e.1 = if keep >= 64 {
                nm
            } else {
                (e.1 << keep) | (nm & ((1u64 << keep) - 1))
            };
            e.0 = e.0.saturating_add(nn);
        }
    }
}
