//! OpenCL engine — init (probe + build of the 2 sources), per-call
//! buffers, `clEnqueueNDRangeKernel`, readback. Correctness is
//! guaranteed by the CPU self-validation in `clops`; this is only
//! plumbing (failure → `None`, never panic).

use super::cl::*;
use super::clfn::*;
use super::clsrc;
use std::ffi::c_void;

/// Device ready + compiled programs (prog64 only if
/// `cl_khr_fp64` is advertised — the build would fail otherwise).
pub struct ClDev {
    pub d: Cld,
    pub prog32: usize,
    pub prog64: usize, // 0 = f64 unsupported
}

/// Probe + build. `None` = no usable OpenCL.
pub fn init() -> Option<ClDev> {
    let d = probe()?;
    let prog32 = build_prog(&d, clsrc::SRC32)?;
    let prog64 = if d.exts.contains("cl_khr_fp64") {
        build_prog(&d, clsrc::SRC64).unwrap_or(0)
    } else {
        0
    };
    Some(ClDev { d, prog32, prog64 })
}

/// Compiles a source; 0 if the build fails (f64 without ext).
fn build_prog(d: &Cld, src: &str) -> Option<usize> {
    unsafe {
        let mut e = 0;
        let s = [src.as_ptr()];
        let l = [src.len()];
        let p = (d.cl.cprog)(d.ctx, 1, s.as_ptr(), l.as_ptr(), &mut e);
        if p == 0 {
            return None;
        }
        let r = (d.cl.build)(
            p, 1, &d.dev, std::ptr::null(), std::ptr::null(),
            std::ptr::null_mut(),
        );
        (r == 0).then_some(p)
    }
}

/// Launches a `prog/name` kernel: `ins` = buffers copied H→D,
/// `osize` = taille de sortie en octets, `extra` = args scalaires
/// `(ptr, size)` already pushed. Return = bytes read D→H.
/// `None` = failure → the caller falls back to CPU.
pub fn run1(
    dv: &ClDev,
    prog: usize,
    name: &str,
    ins: &[&[u8]],
    osize: usize,
    extra: &[(usize, *const c_void)], // (size, ptr) args u32/u64
    nthr: usize,
) -> Option<Vec<u8>> {
    let d = &dv.d;
    unsafe {
        let mut e = 0;
        let kn = std::ffi::CString::new(name).ok()?;
        let k = (d.cl.ckern)(prog, kn.as_ptr() as *const u8, &mut e);
        if k == 0 {
            return None;
        }
        let mut mk = |bytes: &[u8]| {
            let m = (d.cl.cbuf)(
                d.ctx, CL_MEM_READ_WRITE, bytes.len(),
                std::ptr::null_mut(), &mut e,
            );
            if m != 0 {
                (d.cl.wbuf)(
                    d.queue, m, 1, 0, bytes.len(),
                    bytes.as_ptr() as *const c_void, 0,
                    std::ptr::null(), std::ptr::null_mut(),
                );
            }
            m
        };
        let mems: Vec<usize> = ins.iter().map(|b| mk(b)).collect();
        let mo = (d.cl.cbuf)(
            d.ctx, CL_MEM_READ_WRITE, osize, std::ptr::null_mut(), &mut e,
        );
        let ok = mo != 0 && mems.iter().all(|&m| m != 0);
        if ok {
            let mut ai = 0u32;
            for &m in mems.iter().chain(std::iter::once(&mo)) {
                (d.cl.sarg)(k, ai, 8, &m as *const usize as *const c_void);
                ai += 1;
            }
            for &(sz, p) in extra {
                (d.cl.sarg)(k, ai, sz, p);
                ai += 1;
            }
            let g = [nthr];
            (d.cl.ndr)(
                d.queue, k, 1, std::ptr::null(), g.as_ptr(),
                std::ptr::null(), 0, std::ptr::null(), std::ptr::null_mut(),
            );
            (d.cl.finish)(d.queue);
        }
        let mut out = ok.then(|| {
            let mut v = vec![0u8; osize];
            (d.cl.rbuf)(
                d.queue, mo, 1, 0, osize, v.as_mut_ptr() as *mut c_void,
                0, std::ptr::null(), std::ptr::null_mut(),
            );
            v
        });
        for m in mems.iter().chain(std::iter::once(&mo)) {
            if *m != 0 {
                (d.cl.rmem)(*m);
            }
        }
        (d.cl.rker)(k);
        if !ok {
            out = None;
        }
        out
    }
}
