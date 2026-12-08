//! Pré-scan `impl` — trouve les corps `impl Nom {…}` dans le
//! flux de tokens pour les fusionner à la `class` émise au
//! `struct`. `impl Tr for T` (trait) ignoré.

use super::jsl::T;
use std::collections::BTreeMap;

/// Pré-scan des corps `impl Nom {…}` → (spans, noms de méthodes
/// par type). `impl Tr for T` (trait) ignoré.
pub fn scan_impls(
    t: &[T],
) -> (
    BTreeMap<String, Vec<(usize, usize)>>,
    BTreeMap<String, std::collections::BTreeSet<String>>,
) {
    let mut out: BTreeMap<String, Vec<(usize, usize)>> = BTreeMap::new();
    let mut meths: BTreeMap<String, std::collections::BTreeSet<String>> =
        BTreeMap::new();
    let mut i = 0;
    while i < t.len() {
        if !matches!(t.get(i), Some(T::Id(s)) if s == "impl") {
            i += 1;
            continue;
        }
        let mut j = i + 1;
        if matches!(t.get(j), Some(T::Op("<"))) {
            let (mut d, mut k) = (0usize, j);
            while k < t.len() {
                match t.get(k) {
                    Some(T::Op("<")) => d += 1,
                    Some(T::Op(">")) => {
                        d -= 1;
                        if d == 0 {
                            break;
                        }
                    }
                    _ => {}
                }
                k += 1;
            }
            j = k + 1;
        }
        let T::Id(ty) = t.get(j).cloned().unwrap_or(T::Eof) else {
            i += 1;
            continue;
        };
        j += 1;
        // `impl Tr for T` → trait impl → saut
        let mut trait_impl = false;
        let mut k = j;
        while k < t.len() && !matches!(t.get(k), Some(T::P(b'{'))) {
            if matches!(t.get(k), Some(T::Id(s)) if s == "for") {
                trait_impl = true;
            }
            k += 1;
        }
        if trait_impl || !matches!(t.get(k), Some(T::P(b'{'))) {
            i += 1;
            continue;
        }
        // borne `}` correspondante
        let (mut d, mut e) = (1usize, k + 1);
        while e < t.len() {
            match t.get(e) {
                Some(T::P(b'{')) => d += 1,
                Some(T::P(b'}')) => {
                    d -= 1;
                    if d == 0 {
                        break;
                    }
                }
                _ => {}
            }
            e += 1;
        }
        out.entry(ty.clone()).or_default().push((k + 1, e));
        for w in k + 1..e {
            if matches!(t.get(w), Some(T::Id(s)) if s == "fn") {
                if let Some(T::Id(m)) = t.get(w + 1) {
                    meths.entry(ty.clone()).or_default().insert(m.clone());
                }
            }
        }
        i = e + 1;
    }
    (out, meths)
}

