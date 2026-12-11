//! Sliding window of `capable` costs (I-4 cont.) — split out
//! of `caps.rs` (≤150 lines/file rule).

/// Last `W` samples kept — a drifting impl (latency
/// climbing, loaded machine) sees its average slide instead
/// of staying glued to its lifetime average.
pub(crate) const W: usize = 8;

/// Measured cost of an impl: lifetime total (persisted `CPC`) +
/// window of the last `W` calls (`pick` selection).
#[derive(Clone, Default)]
pub(crate) struct Cw {
    /// ns accumulated since process start (`.gspdb` snapshot).
    pub tot: u64,
    /// accumulated calls (carries `PROBE`: RR while < 2).
    pub n: u64,
    ring: [u64; W],
    i: usize,
    filled: usize,
}

impl Cw {
    /// Records one call: lifetime accumulation + window.
    pub(crate) fn push(&mut self, ns: u64) {
        self.tot += ns;
        self.n += 1;
        self.ring[self.i % W] = ns;
        self.i += 1;
        self.filled = (self.filled + 1).min(W);
    }

    /// Window average (the last `filled` calls) —
    /// past `tot/n` no longer counts once the window is full.
    pub(crate) fn wavg(&self) -> u64 {
        self.ring[..self.filled].iter().sum::<u64>() / self.filled.max(1) as u64
    }

    /// Seeds the window with the historical average (`.gspdb` load)
    /// — selection restarts informed; real measures then move it
    /// call by call.
    pub(crate) fn seed(&mut self, avg: u64, n: usize) {
        self.ring[..n.min(W)].fill(avg);
        self.i = 0;
        self.filled = n.min(W);
    }
}

/// impl → (ns accumulated, n) — `juv trace`/`run` merges them
/// into `.gspdb` (`CPC` records: measurement survives runs).
pub fn capcost_snapshot() -> std::collections::BTreeMap<String, (u64, u64)> {
    crate::caps::caps()
        .cost
        .iter()
        .map(|(k, v)| (k.clone(), (v.tot, v.n)))
        .collect()
}

/// Seeds measured costs from a loaded `.gspdb` — `pick` restarts
/// informed (already-sampled impls skip RR). The total
/// also seeds the window (initial decision = recent history).
pub fn capcost_load(m: &std::collections::BTreeMap<String, (u64, u64)>) {
    let mut s = crate::caps::caps();
    for (imp, (ns, n)) in m {
        let e = s.cost.entry(imp.clone()).or_default();
        e.tot += ns;
        e.n += n;
        // The window gets the historical average as a starting
        // point — real measures move it afterwards.
        e.seed(*ns / (*n).max(1), *n as usize);
    }
}
