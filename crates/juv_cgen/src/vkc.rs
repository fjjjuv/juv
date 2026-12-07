//! Dispatch compute : 3 storage buffers f64 → shader SPIR-V
//! `o[i] = a[i] OP b[i]` → readback. Les buffers sont arrondis
//! aux groupes de 64 fils (le shader n'a pas de borne `n` — la
//! queue matelassée est ignorée au readback).
//! Tout échec → `None` ; tout objet créé est détruit en sortie.

use super::vk::*;
use super::vki::{mtype, Gpu};
use std::ffi::c_void;

pub struct Buf {
    pub buf: u64,
    pub mem: u64,
}

pub fn mkbuf(g: &Gpu, size: u64) -> Option<Buf> {
    unsafe {
        let bi = BufInfo {
            stype: 12, pnext: std::ptr::null(), flags: 0,
            size, usage: STORAGE, share: 0,
            nqf: 0, qf: std::ptr::null(),
        };
        let mut buf = 0u64;
        if (g.vk.cbuf)(g.dev, &bi, std::ptr::null(), &mut buf) != 0 {
            return None;
        }
        let mut req = MemReq { size: 0, align: 0, bits: 0 };
        (g.vk.breq)(g.dev, buf, &mut req);
        let mt = mtype(&g.mp, req.bits)?;
        let mi = MemAlloc {
            stype: 5, pnext: std::ptr::null(), size: req.size, mtype: mt,
        };
        let mut mem = 0u64;
        if (g.vk.alloc)(g.dev, &mi, std::ptr::null(), &mut mem) != 0 {
            (g.vk.dbuf)(g.dev, buf, std::ptr::null());
            return None;
        }
        if (g.vk.bind)(g.dev, buf, mem, 0) != 0 {
            (g.vk.dbuf)(g.dev, buf, std::ptr::null());
            (g.vk.fmem)(g.dev, mem, std::ptr::null());
            return None;
        }
        Some(Buf { buf, mem })
    }
}

pub fn free(g: &Gpu, b: Buf) {
    unsafe {
        (g.vk.dbuf)(g.dev, b.buf, std::ptr::null());
        (g.vk.fmem)(g.dev, b.mem, std::ptr::null());
    }
}

pub(super) fn write_in(g: &Gpu, b: &Buf, data: &[f64], cap: usize) -> Option<()> {
    unsafe {
        let mut p: *mut c_void = std::ptr::null_mut();
        if (g.vk.map)(g.dev, b.mem, 0, (cap * 8) as u64, 0, &mut p) != 0 {
            return None;
        }
        let dst = p as *mut f64;
        std::ptr::copy_nonoverlapping(data.as_ptr(), dst, data.len());
        for i in data.len()..cap {
            *dst.add(i) = 0.0;
        }
        (g.vk.unmap)(g.dev, b.mem);
        Some(())
    }
}

pub fn run(g: &Gpu, mul: bool, a: &[f64], b: &[f64]) -> Option<Vec<f64>> {
    let n = a.len();
    if n == 0 || n != b.len() {
        return None;
    }
    let cap = ((n + 63) / 64) * 64;
    let bytes = (cap * 8) as u64;
    unsafe {
        let ba = mkbuf(g, bytes)?;
        let bb = match mkbuf(g, bytes) {
            Some(b) => b,
            None => {
                free(g, ba);
                return None;
            }
        };
        let bo = match mkbuf(g, bytes) {
            Some(b) => b,
            None => {
                free(g, ba);
                free(g, bb);
                return None;
            }
        };
        let ok = write_in(g, &ba, a, cap).and_then(|_| write_in(g, &bb, b, cap));
        let words = super::spv::shader(mul);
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
                let mut out = vec![0.0f64; n];
                std::ptr::copy_nonoverlapping(p as *const f64, out.as_mut_ptr(), n);
                (g.vk.unmap)(g.dev, bo.mem);
                free(g, bo);
                return Some(out);
            }
        }
        free(g, bo);
        None
    }
}
