//! Dispatch matmul : `a`(M·K) × `b`(K·N) → `o`(M·N) — shader
//! `spv2::matmul`, dims cuites en constantes. Buffers NON arrondis
//! pour a/b (le shader n'écrit que gx<MN ; les lectures restent
//! dans les bornes quand i<M) — padding nécessaire seulement sur
//! `o` et pour les lectures b[k*N+j] au-delà de la matrice ?
//! Non : gx<MN garantit i<M et j<N → indices a/b toujours bornés.
//! `cap` arrondit seulement le nombre de FILS (workgroups de 64) ;
//! les buffers gardent leurs tailles exactes. Échec → `None`.

use super::vk::*;
use super::vkc::{free, mkbuf, write_in};
use super::vki::Gpu;
use std::ffi::c_void;

/// `a` M·K, `b` K·N → `Some(o)` M·N ; `None` = CPU garde la main.
pub fn run_mm(g: &Gpu, a: &[f64], m: usize, k: usize, b: &[f64], n: usize) -> Option<Vec<f64>> {
    if a.len() != m * k || b.len() != k * n || m * n == 0 {
        return None;
    }
    let mn = m * n;
    let cap = ((mn + 63) / 64) * 64; // fils groupés par 64
    let (sa, sb, so) = ((a.len() * 8) as u64, (b.len() * 8) as u64, (cap * 8) as u64);
    unsafe {
        let ba = mkbuf(g, sa)?;
        let bb = match mkbuf(g, sb) {
            Some(x) => x,
            None => {
                free(g, ba);
                return None;
            }
        };
        let bo = match mkbuf(g, so) {
            Some(x) => x,
            None => {
                free(g, ba);
                free(g, bb);
                return None;
            }
        };
        let ok = write_in(g, &ba, a, a.len())
            .and_then(|_| write_in(g, &bb, b, b.len()))
            .and_then(|_| {
                let words = super::spv2::matmul(n as u32, k as u32, mn as u32);
                let smi = ShMod {
                    stype: 16, pnext: std::ptr::null(), flags: 0,
                    size: words.len() * 4, code: words.as_ptr(),
                };
                let mut sm = 0u64;
                if (g.vk.cshader)(g.dev, &smi, std::ptr::null(), &mut sm) != 0 {
                    return None;
                }
                let r = super::vkr::pipe_run(g, sm, ba.buf, bb.buf, bo.buf, [sa, sb, so], cap);
                (g.vk.dshader)(g.dev, sm, std::ptr::null());
                r
            });
        let out = ok.and_then(|_| {
            let mut p: *mut c_void = std::ptr::null_mut();
            if (g.vk.map)(g.dev, bo.mem, 0, so, 0, &mut p) != 0 {
                return None;
            }
            let mut o = vec![0.0f64; mn];
            std::ptr::copy_nonoverlapping(p as *const f64, o.as_mut_ptr(), mn);
            (g.vk.unmap)(g.dev, bo.mem);
            Some(o)
        });
        free(g, ba);
        free(g, bb);
        free(g, bo);
        out
    }
}
