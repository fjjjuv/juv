//! Dispatch compute **i32** : `o[i] = a[i] OP b[i]` — miroir de
//! `vkc::run` mais éléments 4 octets (`spv::shader_i`). Fil entier
//! natif (zéro `Float64`) pour les tenseurs d'`Int` qui tiennent
//! en i32. Échec → `None` ; tout objet créé est détruit en sortie.

use super::vk::*;
use super::vkc::{free, mkbuf, Buf};
use super::vki::Gpu;
use std::ffi::c_void;

fn write_in_i(g: &Gpu, b: &Buf, data: &[i32], cap: usize) -> Option<()> {
    unsafe {
        let mut p: *mut c_void = std::ptr::null_mut();
        if (g.vk.map)(g.dev, b.mem, 0, (cap * 4) as u64, 0, &mut p) != 0 {
            return None;
        }
        let dst = p as *mut i32;
        std::ptr::copy_nonoverlapping(data.as_ptr(), dst, data.len());
        for i in data.len()..cap {
            *dst.add(i) = 0;
        }
        (g.vk.unmap)(g.dev, b.mem);
        Some(())
    }
}

/// `a[i] OP b[i]` i32 → `Some(o)` ; `None` = CPU garde la main.
pub fn run_i(g: &Gpu, mul: bool, a: &[i32], b: &[i32]) -> Option<Vec<i32>> {
    let n = a.len();
    if n == 0 || n != b.len() {
        return None;
    }
    let cap = ((n + 63) / 64) * 64;
    let bytes = (cap * 4) as u64;
    unsafe {
        let ba = mkbuf(g, bytes)?;
        let bb = match mkbuf(g, bytes) {
            Some(x) => x,
            None => {
                free(g, ba);
                return None;
            }
        };
        let bo = match mkbuf(g, bytes) {
            Some(x) => x,
            None => {
                free(g, ba);
                free(g, bb);
                return None;
            }
        };
        let ok = write_in_i(g, &ba, a, cap).and_then(|_| write_in_i(g, &bb, b, cap));
        let words = super::spv::shader_i(mul);
        let smi = ShMod {
            stype: 16, pnext: std::ptr::null(), flags: 0,
            size: words.len() * 4, code: words.as_ptr(),
        };
        let mut sm = 0u64;
        let ok = ok.and_then(|_| {
            if (g.vk.cshader)(g.dev, &smi, std::ptr::null(), &mut sm) == 0 {
                Some(())
            } else {
                None
            }
        });
        let r = ok.and_then(|_| {
            super::vkr::pipe_run(g, sm, ba.buf, bb.buf, bo.buf, [bytes; 3], cap)
        });
        if sm != 0 {
            (g.vk.dshader)(g.dev, sm, std::ptr::null());
        }
        free(g, ba);
        free(g, bb);
        if r.is_some() {
            let mut p: *mut c_void = std::ptr::null_mut();
            if (g.vk.map)(g.dev, bo.mem, 0, bytes, 0, &mut p) == 0 {
                let mut out = vec![0i32; n];
                std::ptr::copy_nonoverlapping(p as *const i32, out.as_mut_ptr(), n);
                (g.vk.unmap)(g.dev, bo.mem);
                free(g, bo);
                return Some(out);
            }
        }
        free(g, bo);
        None
    }
}
