//! T4b — **async** dispatch: `submit_ew` records + submits with
//! fence WITHOUT `qwait`; `job_wait` waits the fence then reads
//! the output and destroys everything. `Job` keeps buffers+shader+
//! pipeline alive between the two.

use super::vk::*;
use super::vkc::{free, mkbuf, write_in, Buf};
use super::vki::Gpu;
use super::vkj::*;
use super::vkr::{drop_pipe, record, submit};
use super::vkt::*;
use std::ffi::c_void;

/// Async job (T4b): everything that must stay alive until
/// `vkWaitForFences` — buffers, shader, pipeline, fence.
pub struct Job {
    p: Pipe,
    fence: u64,
    sm: u64,
    ba: Buf,
    bb: Buf,
    bo: Buf,
    n: usize,
    bytes: u64,
}

/// `o[i] = a[i] OP b[i]` submitted **without waiting** — `Some(Job)`
/// armed with a fence; `None` = construction failed (all destroyed).
pub fn submit_ew(g: &Gpu, mul: bool, a: &[f64], b: &[f64]) -> Option<Job> {
    let n = a.len();
    if n == 0 || n != b.len() {
        return None;
    }
    let cap = ((n + 63) / 64) * 64;
    let bytes = (cap * 8) as u64;
    unsafe {
        let (ba, bb, bo) = (mkbuf(g, bytes)?, mkbuf(g, bytes)?, mkbuf(g, bytes)?);
        let ok = write_in(g, &ba, a, cap).and_then(|_| write_in(g, &bb, b, cap));
        let words = super::spv::shader(mul);
        let smi = ShMod {
            stype: 16, pnext: std::ptr::null(), flags: 0,
            size: words.len() * 4, code: words.as_ptr(),
        };
        let mut sm = 0u64;
        if ok.is_none()
            || (g.vk.cshader)(g.dev, &smi, std::ptr::null(), &mut sm) != 0
        {
            for x in [ba, bb, bo] {
                free(g, x);
            }
            return None;
        }
        let fi = FenceInfo { stype: 8, pnext: std::ptr::null(), flags: 0 };
        let mut fence = 0u64;
        let p = setup(g, sm, ba.buf, bb.buf, bo.buf, [bytes; 3]);
        if (g.vk.cfence)(g.dev, &fi, std::ptr::null(), &mut fence) != 0
            || p.is_none()
        {
            for x in [ba, bb, bo] {
                free(g, x);
            }
            (g.vk.dshader)(g.dev, sm, std::ptr::null());
            if let Some(p) = p {
                drop_pipe(g, p);
            }
            if fence != 0 {
                (g.vk.dfence)(g.dev, fence, std::ptr::null());
            }
            return None;
        }
        let p = p.unwrap();
        record(g, &p, cap, &[], &[]);
        if !submit(g, &p, fence) {
            drop_pipe(g, p);
            for x in [ba, bb, bo] {
                free(g, x);
            }
            (g.vk.dshader)(g.dev, sm, std::ptr::null());
            (g.vk.dfence)(g.dev, fence, std::ptr::null());
            return None;
        }
        Some(Job { p, fence, sm, ba, bb, bo, n, bytes })
    }
}

/// Waits for the job's fence then reads the output buffer — frees
/// everything (fence, pipeline, shader, buffers) no matter what.
pub fn job_wait(g: &Gpu, j: Job) -> Option<Vec<f64>> {
    unsafe {
        let ok = (g.vk.wfences)(g.dev, 1, &j.fence, 1, u64::MAX) == 0;
        let out = ok.then(|| {
            let mut p: *mut c_void = std::ptr::null_mut();
            if (g.vk.map)(g.dev, j.bo.mem, 0, j.bytes, 0, &mut p) != 0 {
                return None;
            }
            let mut v = vec![0.0f64; j.n];
            std::ptr::copy_nonoverlapping(p as *const f64, v.as_mut_ptr(), j.n);
            (g.vk.unmap)(g.dev, j.bo.mem);
            Some(v)
        }).flatten();
        (g.vk.dfence)(g.dev, j.fence, std::ptr::null());
        drop_pipe(g, j.p);
        for x in [j.ba, j.bb, j.bo] {
            free(g, x);
        }
        (g.vk.dshader)(g.dev, j.sm, std::ptr::null());
        out
    }
}
