//! Helpers Metal — `lib` (newLibraryWithSource:) et `pso`
//! (newComputePipelineStateWithFunction: caché). Séparés de
//! `mtld` pour la règle ≤150 lignes.

use super::mtl::Mt;
use std::sync::Mutex;

/// Cache pipelines (lib, nom) → pso — le coût de création d'un
/// pipeline est non négligeable ; processus-scopé volontairement.
static PSOS: Mutex<Vec<(usize, String, usize)>> = Mutex::new(Vec::new());

/// `newLibraryWithSource:options:error:` ; `None` si le pilote
/// refuse la source (ex. fp64 non supporté par le device).
pub fn lib(d: &Mt, src: &str) -> Option<usize> {
    let o = &d.o;
    unsafe {
        let ns = o.ns(src);
        if ns == 0 {
            return None;
        }
        let mut e = 0usize;
        let l = o.s3(
            d.dev,
            o.sel("newLibraryWithSource:options:error:"),
            ns,
            0,
            &mut e as *mut usize as usize,
        );
        o.rel(ns);
        (l != 0).then_some(l)
    }
}

/// Pipeline caché : `newFunctionWithName:` +
/// `newComputePipelineStateWithFunction:error:` au premier usage.
pub fn pso(d: &Mt, lib: usize, name: &str) -> Option<usize> {
    {
        let g = PSOS.lock().ok()?;
        if let Some(&(_, _, p)) =
            g.iter().find(|(l, n, _)| *l == lib && n == name)
        {
            return Some(p);
        }
    }
    let o = &d.o;
    unsafe {
        let nf = o.ns(name);
        let f = o.s1(lib, o.sel("newFunctionWithName:"), nf);
        o.rel(nf);
        if f == 0 {
            return None;
        }
        let mut e = 0usize;
        let p = o.s2(
            d.dev,
            o.sel("newComputePipelineStateWithFunction:error:"),
            f,
            &mut e as *mut usize as usize,
        );
        o.rel(f);
        if p == 0 {
            return None;
        }
        PSOS.lock().ok()?.push((lib, name.to_string(), p));
        Some(p)
    }
}
