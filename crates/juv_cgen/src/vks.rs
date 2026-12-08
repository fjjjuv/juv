//! Chemin **staging** (T4) : buffers DEVICE_LOCAL non mappables +
//! staging HOST_VISIBLE — le host écrit en staging, `vkCmdCopyBuffer`
//! monte sur le device, le compute tourne en device-local, la sortie
//! redescend en staging pour le readback. `pipe_run2` enregistre les
//! copies + barrières dans le même cmdbuf que le dispatch.
//! `None` partout en cas d'échec — `run` (direct) garde la main.

use super::vk::*;
use super::vkc::{free, write_in, Buf};
use super::vki::{mtype, mtype_dl, Gpu};
use super::vkt::*;
use std::ffi::c_void;

/// `true` = le device expose une mémoire device-local distincte
/// (staging rentable ; sinon le chemin direct est déjà optimal).
/// Sonde via les `bits` d'un buffer témoin (usage STORAGE+transfers).
pub fn has_dl(g: &Gpu) -> bool {
    let mut req = MemReq { size: 0, align: 0, bits: 0 };
    unsafe {
        let bi = BufInfo {
            stype: 12, pnext: std::ptr::null(), flags: 0,
            size: 8, usage: STORAGE | COPY_SRC | COPY_DST, share: 0,
            nqf: 0, qf: std::ptr::null(),
        };
        let mut buf = 0u64;
        if (g.vk.cbuf)(g.dev, &bi, std::ptr::null(), &mut buf) != 0 {
            return false;
        }
        (g.vk.breq)(g.dev, buf, &mut req);
        (g.vk.dbuf)(g.dev, buf, std::ptr::null());
    }
    mtype_dl(&g.mp, req.bits).is_some()
}

/// Buffer `usage` avec type mémoire `dl` (DEVICE_LOCAL) ou
/// HOST_VISIBLE — `None` si le device n'offre pas le type requis.
fn mkbuf_t(g: &Gpu, size: u64, usage: u32, dl: bool) -> Option<Buf> {
    unsafe {
        let bi = BufInfo {
            stype: 12, pnext: std::ptr::null(), flags: 0,
            size, usage, share: 0, nqf: 0, qf: std::ptr::null(),
        };
        let mut buf = 0u64;
        if (g.vk.cbuf)(g.dev, &bi, std::ptr::null(), &mut buf) != 0 {
            return None;
        }
        let mut req = MemReq { size: 0, align: 0, bits: 0 };
        (g.vk.breq)(g.dev, buf, &mut req);
        let pick = if dl { mtype_dl(&g.mp, req.bits) } else { mtype(&g.mp, req.bits) };
        let Some(mt) = pick else {
            (g.vk.dbuf)(g.dev, buf, std::ptr::null());
            return None;
        };
        let mi = MemAlloc {
            stype: 5, pnext: std::ptr::null(), size: req.size, mtype: mt,
        };
        let mut mem = 0u64;
        if (g.vk.alloc)(g.dev, &mi, std::ptr::null(), &mut mem) != 0
            || (g.vk.bind)(g.dev, buf, mem, 0) != 0
        {
            (g.vk.dbuf)(g.dev, buf, std::ptr::null());
            if mem != 0 {
                (g.vk.fmem)(g.dev, mem, std::ptr::null());
            }
            return None;
        }
        Some(Buf { buf, mem })
    }
}

/// `o[i] = a[i] OP b[i]` via staging→device-local→staging.
/// `Some(o)` ; `None` = le chemin direct `vkc::run` garde la main.
pub fn run_st(g: &Gpu, mul: bool, a: &[f64], b: &[f64]) -> Option<Vec<f64>> {
    let n = a.len();
    if n == 0 || n != b.len() {
        return None;
    }
    let cap = ((n + 63) / 64) * 64;
    let bytes = (cap * 8) as u64;
    unsafe {
        // Staging HOST_VISIBLE (COPY_SRC|DST) + device-local STORAGE.
        let mk = |dl| mkbuf_t(g, bytes, if dl { STORAGE | COPY_SRC | COPY_DST } else { COPY_SRC | COPY_DST }, dl);
        let (sa, sb, so) = (mk(false)?, mk(false)?, mk(false)?);
        let (da, db, d_o) = (mk(true)?, mk(true)?, mk(true)?);
        let ok = write_in(g, &sa, a, cap).and_then(|_| write_in(g, &sb, b, cap));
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
            super::vkr::pipe_run2(
                g, sm, da.buf, db.buf, d_o.buf, [bytes; 3], cap,
                &[(sa.buf, da.buf, bytes), (sb.buf, db.buf, bytes)],
                &[(d_o.buf, so.buf, bytes)],
            )
        });
        if sm != 0 {
            (g.vk.dshader)(g.dev, sm, std::ptr::null());
        }
        let out = r.and_then(|_| {
            let mut p: *mut c_void = std::ptr::null_mut();
            if (g.vk.map)(g.dev, so.mem, 0, bytes, 0, &mut p) != 0 {
                return None;
            }
            let mut v = vec![0.0f64; n];
            std::ptr::copy_nonoverlapping(p as *const f64, v.as_mut_ptr(), n);
            (g.vk.unmap)(g.dev, so.mem);
            Some(v)
        });
        for x in [sa, sb, so, da, db, d_o] {
            free(g, x);
        }
        out
    }
}
