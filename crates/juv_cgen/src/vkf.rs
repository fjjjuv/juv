//! Dispatch compute **f32** (T4c) : `o[i] = a[i] OP b[i]` —
//! mirror of `vki32`, 4-byte elements (`spv4::shader_f32`).
//! Failure → `None`; every created object is destroyed on exit.

use super::vk::*;
use super::vkc::{free, mkbuf, Buf};
use super::vki::Gpu;
use std::ffi::c_void;

fn write_in_f(g: &Gpu, b: &Buf, data: &[f32], cap: usize) -> Option<()> {
    unsafe {
        let mut p: *mut c_void = std::ptr::null_mut();
        if (g.vk.map)(g.dev, b.mem, 0, (cap * 4) as u64, 0, &mut p) != 0 {
            return None;
        }
        let dst = p as *mut f32;
        std::ptr::copy_nonoverlapping(data.as_ptr(), dst, data.len());
        for i in data.len()..cap {
            *dst.add(i) = 0.0;
        }
        (g.vk.unmap)(g.dev, b.mem);
        Some(())
    }
}

/// `a[i] OP b[i]` f32 → `Some(o)`; `None` = CPU keeps the hand.
pub fn run_f(g: &Gpu, mul: bool, a: &[f32], b: &[f32]) -> Option<Vec<f32>> {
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
        let ok = write_in_f(g, &ba, a, cap).and_then(|_| write_in_f(g, &bb, b, cap));
        let words = super::spv4::shader_f32(mul);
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
                let mut out = vec![0f32; n];
                std::ptr::copy_nonoverlapping(p as *const f32, out.as_mut_ptr(), n);
                (g.vk.unmap)(g.dev, bo.mem);
                free(g, bo);
                return Some(out);
            }
        }
        free(g, bo);
        None
    }
}
