//! Dépendances + rapport de l'IR polyédrique (M8) — extraits
//! de `poly.rs`/`poly2.rs` (≤150).

use crate::poly::{Affine, Dep, Nest};

/// Dépendances d'un ensemble de nids (récursif dans `inner`).
/// Une dép existe entre une écriture et toute autre ref sur le
/// même tableau ; `dist` = `subs_autre − subs_écriture` quand il
/// est constant (vecteur de distance polyédrique).
pub fn deps_of(nests: &[Nest]) -> Vec<Dep> {
    let mut out = Vec::new();
    fn go(n: &Nest, out: &mut Vec<Dep>) {
        for (a, w) in n.refs.iter().enumerate() {
            for (b, r) in n.refs.iter().enumerate() {
                if a == b || r.arr != w.arr || r.subs.len() != w.subs.len() {
                    continue;
                }
                // W→R (flow) / W→W (output) / R→W (anti).
                let kind = match (w.write, r.write) {
                    (true, true) => "W→W",
                    (true, false) => "W→R",
                    (false, true) => "R→W",
                    _ => continue, // R→R : pas de dépendance
                };
                out.push(Dep {
                    arr: w.arr.clone(),
                    kind,
                    dist: dist(&w.subs, &r.subs),
                });
            }
        }
        for i in &n.inner {
            go(i, out);
        }
    }
    for n in nests {
        go(n, &mut out);
    }
    out
}

/// `b − a` par dimension, constant seulement si les termes
/// affines s'annulent (même combinaison linéaire des variables).
fn dist(a: &[Option<Affine>], b: &[Option<Affine>]) -> Option<Vec<i64>> {
    a.iter()
        .zip(b)
        .map(|(x, y)| match (x, y) {
            (Some(x), Some(y)) if x.t == y.t => Some(y.c - x.c),
            _ => None,
        })
        .collect()
}

/// Rendu texte : `juv poly <file>`.
pub fn report(nests: &[Nest], deps: &[Dep]) -> String {
    let mut s = String::new();
    let poly = count(nests, true);
    s.push_str(&format!(
        "{} nids ({} polyédriques), {} dépendances\n",
        count(nests, false),
        poly,
        deps.len()
    ));
    for n in nests {
        show(n, 1, &mut s);
    }
    for d in deps {
        let v = d
            .dist
            .as_ref()
            .map(|v| format!("{v:?}"))
            .unwrap_or_else(|| "?".into());
        s.push_str(&format!("  dep {} {} dist={}\n", d.arr, d.kind, v));
    }
    s
}

fn count(ns: &[Nest], poly: bool) -> usize {
    ns.iter()
        .map(|n| (if poly { n.bound.is_some() as usize } else { 1 }) + count(&n.inner, poly))
        .sum()
}

fn show(n: &Nest, d: usize, s: &mut String) {
    let pad = "  ".repeat(d);
    match &n.bound {
        Some(b) => s.push_str(&format!(
            "{pad}for {} in [{}, {}) step {}\n",
            n.var,
            fmt(&b.lo),
            fmt(&b.hi),
            b.step
        )),
        None => s.push_str(&format!("{pad}for {} — non polyédrique\n", n.var)),
    }
    for r in &n.refs {
        let w = if r.write { "W" } else { "R" };
        let subs: Vec<String> = r
            .subs
            .iter()
            .map(|a| a.as_ref().map(fmt).unwrap_or_else(|| "?".into()))
            .collect();
        s.push_str(&format!("{pad}  {} {}[{}]\n", w, r.arr, subs.join(",")));
    }
    for i in &n.inner {
        show(i, d + 1, s);
    }
}

/// `c + a*i + b*j` lisible.
pub fn fmt(a: &Affine) -> String {
    let mut s = String::new();
    if a.c != 0 || a.t.is_empty() {
        s.push_str(&a.c.to_string());
    }
    for (n, k) in &a.t {
        if !s.is_empty() {
            s.push_str(if *k < 0 { " - " } else { " + " });
        } else if *k < 0 {
            s.push('-');
        }
        let k = k.abs();
        if k != 1 {
            s.push_str(&k.to_string());
            s.push('*');
        }
        s.push_str(n);
    }
    s
}
