//! Moteur OpenCL — init (probe + build des 2 sources), buffers
//! par appel, `clEnqueueNDRangeKernel`, lecture. La correction
//! est garantie par l'auto-validation CPU dans `clops` ; ici on
//! ne fait que la plomberie (échec → `None`, jamais de panique).

use super::cl::*;
use super::clfn::*;
use super::clsrc;
use std::ffi::c_void;

/// Device prêt + programmes compilés (prog64 seulement si
/// `cl_khr_fp64` est annoncé — le build échouerait sinon).
pub struct ClDev {
    pub d: Cld,
    pub prog32: usize,
    pub prog64: usize, // 0 = f64 non supporté
}

/// Probe + build. `None` = pas d'OpenCL exploitable.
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

/// Compile une source ; 0 si le build échoue (f64 sans ext).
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

/// Lance un kernel `prog/name` : `ins` = buffers à copier H→D,
/// `osize` = taille de sortie en octets, `extra` = args scalaires
/// `(ptr, size)` déjà empilés. Retour = octets lus D→H.
/// `None` = échec → le caller retombe sur CPU.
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
