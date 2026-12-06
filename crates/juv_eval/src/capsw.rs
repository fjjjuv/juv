//! Fenêtre glissante des coûts `capable` (I-4 suite) — extraite
//! de `caps.rs` (règle ≤150 lignes/fichier).

/// `W` derniers échantillons retenus — une impl qui dérive (latence
/// réseau montant, machine chargée) voit sa moyenne glisser au
/// lieu de rester collée à sa moyenne à vie.
pub(crate) const W: usize = 8;

/// Coût mesuré d'une impl : total à vie (persisté `CPC`) +
/// fenêtre des `W` derniers appels (sélection `pick`).
#[derive(Clone, Default)]
pub(crate) struct Cw {
    /// ns cumulés depuis le début du processus (snapshot `.gspdb`).
    pub tot: u64,
    /// appels cumulés (porte `PROBE` : RR tant que < 2).
    pub n: u64,
    ring: [u64; W],
    i: usize,
    filled: usize,
}

impl Cw {
    /// Mesure d'un appel : cumul à vie + fenêtre.
    pub(crate) fn push(&mut self, ns: u64) {
        self.tot += ns;
        self.n += 1;
        self.ring[self.i % W] = ns;
        self.i += 1;
        self.filled = (self.filled + 1).min(W);
    }

    /// Moyenne de la fenêtre (les `filled` derniers appels) —
    /// `tot/n` du passé ne compte plus une fois la fenêtre pleine.
    pub(crate) fn wavg(&self) -> u64 {
        self.ring[..self.filled].iter().sum::<u64>() / self.filled.max(1) as u64
    }

    /// Sème la fenêtre avec la moyenne historique (load `.gspdb`)
    /// — la sélection repart informée ; les mesures réelles la
    /// déplacent ensuite appel par appel.
    pub(crate) fn seed(&mut self, avg: u64, n: usize) {
        self.ring[..n.min(W)].fill(avg);
        self.i = 0;
        self.filled = n.min(W);
    }
}

/// impl → (ns cumulés, n) — `juv trace`/`run` les merge dans
/// `.gspdb` (records `CPC` : la mesure survit entre runs).
pub fn capcost_snapshot() -> std::collections::BTreeMap<String, (u64, u64)> {
    crate::caps::caps()
        .cost
        .iter()
        .map(|(k, v)| (k.clone(), (v.tot, v.n)))
        .collect()
}

/// Sème les coûts mesurés d'un `.gspdb` chargé — `pick` repart
/// informé (les impls déjà échantillonnées skip le RR). Le cumul
/// sème aussi la fenêtre (décision initiale = historique récent).
pub fn capcost_load(m: &std::collections::BTreeMap<String, (u64, u64)>) {
    let mut s = crate::caps::caps();
    for (imp, (ns, n)) in m {
        let e = s.cost.entry(imp.clone()).or_default();
        e.tot += ns;
        e.n += n;
        // La fenêtre reçoit la moyenne historique comme point de
        // départ — les mesures réelles la déplaceront ensuite.
        e.seed(*ns / (*n).max(1), *n as usize);
    }
}
