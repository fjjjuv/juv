//! Réduction `Σ a[i]` **multi-pass** : chaque passe lance le shader
//! `spv3::reduce(half, n)` — `o[gx] = a[gx] + a[gx+half]` — puis on
//! permute les deux buffers (ping-pong) jusqu'à `n == 1`. `log₂(n)`
//! soumissions, une `vkr::pipe_run` chacune (binding 1 = dummy,
//! même buffer que l'entrée). Échec → `None` (CPU garde la main).

use super::vk::*;
use super::vkc::{free, mkbuf, write_in};
use super::vki::Gpu;
use std::ffi::c_void;

/// `Some(Σ a[i])` ; `None` = CPU garde la sémantique.
pub fn run_red(g: &Gpu, a: &[f64]) -> Option<f64> {
    let mut n = a.len();
    if n == 0 {
        return None;
    }
    let cap0 = ((n + 63) / 64) * 64; // première passe = max de fils
    let bytes = (cap0 * 8) as u64;
    unsafe {
        let mut cur = mkbuf(g, bytes)?;
        let mut nxt = match mkbuf(g, bytes) {
            Some(b) => b,
            None => {
                free(g, cur);
                return None;
            }
        };
        let mut ok = write_in(g, &cur, a, n);
        while ok.is_some() && n > 1 {
            let half = n.div_ceil(2);
            let words = super::spv3::reduce(half as u32, n as u32);
            let smi = ShMod {
                stype: 16, pnext: std::ptr::null(), flags: 0,
                size: words.len() * 4, code: words.as_ptr(),
            };
            let mut sm = 0u64;
            if (g.vk.cshader)(g.dev, &smi, std::ptr::null(), &mut sm) != 0 {
                ok = None;
                break;
            }
            // fils = `half` arrondis au groupe de 64 ; binding 1 =
            // dummy (même buffer que l'entrée, jamais lu).
            let cap = half.div_ceil(64) * 64;
            ok = super::vkr::pipe_run(
                g, sm, cur.buf, cur.buf, nxt.buf, [bytes; 3], cap,
            );
            (g.vk.dshader)(g.dev, sm, std::ptr::null());
            std::mem::swap(&mut cur, &mut nxt);
            n = half;
        }
        let out = ok.and_then(|_| {
            let mut p: *mut c_void = std::ptr::null_mut();
            if (g.vk.map)(g.dev, cur.mem, 0, 8, 0, &mut p) != 0 {
                return None;
            }
            let v = *(p as *const f64);
            (g.vk.unmap)(g.dev, cur.mem);
            Some(v)
        });
        free(g, cur);
        free(g, nxt);
        out
    }
}

/// `Σ a[i]` **f32** (T4c) — même ping-pong, éléments 4 octets,
/// shader `spv4::reduce_f32`. `None` = CPU garde la main.
pub fn run_red_f32(g: &Gpu, a: &[f32]) -> Option<f32> {
    let mut n = a.len();
    if n == 0 {
        return None;
    }
    let cap0 = ((n + 63) / 64) * 64;
    let bytes = (cap0 * 4) as u64;
    unsafe {
        let mut cur = mkbuf(g, bytes)?;
        let mut nxt = match mkbuf(g, bytes) {
            Some(b) => b,
            None => {
                free(g, cur);
                return None;
            }
        };
        // Écriture f32 directe (miroir de write_in, pas de f64).
        let ok0 = {
            let mut p: *mut c_void = std::ptr::null_mut();
            if (g.vk.map)(g.dev, cur.mem, 0, bytes, 0, &mut p) != 0 {
                None
            } else {
                let dst = p as *mut f32;
                std::ptr::copy_nonoverlapping(a.as_ptr(), dst, n);
                for i in n..cap0 {
                    *dst.add(i) = 0.0;
                }
                (g.vk.unmap)(g.dev, cur.mem);
                Some(())
            }
        };
        let mut ok = ok0;
        while ok.is_some() && n > 1 {
            let half = n.div_ceil(2);
            let words = super::spv4::reduce_f32(half as u32, n as u32);
            let smi = ShMod {
                stype: 16, pnext: std::ptr::null(), flags: 0,
                size: words.len() * 4, code: words.as_ptr(),
            };
            let mut sm = 0u64;
            if (g.vk.cshader)(g.dev, &smi, std::ptr::null(), &mut sm) != 0 {
                ok = None;
                break;
            }
            let cap = half.div_ceil(64) * 64;
            ok = super::vkr::pipe_run(
                g, sm, cur.buf, cur.buf, nxt.buf, [bytes; 3], cap,
            );
            (g.vk.dshader)(g.dev, sm, std::ptr::null());
            std::mem::swap(&mut cur, &mut nxt);
            n = half;
        }
        let out = ok.and_then(|_| {
            let mut p: *mut c_void = std::ptr::null_mut();
            if (g.vk.map)(g.dev, cur.mem, 0, 4, 0, &mut p) != 0 {
                return None;
            }
            let v = *(p as *const f32);
            (g.vk.unmap)(g.dev, cur.mem);
            Some(v)
        });
        free(g, cur);
        free(g, nxt);
        out
    }
}
