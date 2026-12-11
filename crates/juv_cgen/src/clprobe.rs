//! OpenCL probe — compiles `jv_add` f32 on the real device and
//! checks [1,2,3]+[4,5,6]=[5,7,9]. Per-step report.

use super::cl;
use super::clfn;
use std::ffi::c_void;

pub fn probe() -> String {
    let mut log = String::new();
    let d = match cl::probe_d() {
        Ok(d) => d,
        Err(e) => return format!("echec: {e}"),
    };
    log.push_str(&format!("device={} exts_f64={} ", d.name,
        d.exts.contains("cl_khr_fp64")));
    // Compiles the REAL source (`clsrc::SRC32` — 6 kernels): if the
    // driver rejects a kernel, we see the exact build log.
    unsafe {
        let mut e = 0;
        let src = [super::clsrc::SRC32.as_ptr()];
        let lens = [super::clsrc::SRC32.len()];
        let prog = (d.cl.cprog)(
            d.ctx, 1, src.as_ptr(), lens.as_ptr(), &mut e,
        );
        if prog == 0 {
            log.push_str(&format!("cprog={e}"));
            return log;
        }
        let b = (d.cl.build)(
            prog, 1, &d.dev, std::ptr::null(), std::ptr::null(),
            std::ptr::null_mut(),
        );
        if b != 0 {
            let mut sz = 0usize;
            let _ = (d.cl.pbinfo)(
                prog, d.dev, clfn::CL_PROGRAM_BUILD_LOG, 0,
                std::ptr::null_mut(), &mut sz,
            );
            let mut buf = vec![0u8; sz.min(4096)];
            let _ = (d.cl.pbinfo)(
                prog, d.dev, clfn::CL_PROGRAM_BUILD_LOG, buf.len(),
                buf.as_mut_ptr() as *mut c_void, &mut sz,
            );
            log.push_str(&format!(
                "build={b} log={}",
                String::from_utf8_lossy(&buf)
            ));
            return log;
        }
        let kn = std::ffi::CString::new("jv_add").unwrap();
        let k = (d.cl.ckern)(prog, kn.as_ptr() as *const u8, &mut e);
        if k == 0 {
            log.push_str(&format!("ckern={e}"));
            return log;
        }
        let a: [f32; 3] = [1.0, 2.0, 3.0];
        let b2: [f32; 3] = [4.0, 5.0, 6.0];
        let mk = |fl: u64| (d.cl.cbuf)(d.ctx, fl, 12, std::ptr::null_mut(), &mut { 0 });
        let (pa, pb, po) = (mk(1), mk(1), mk(1));
        (d.cl.wbuf)(d.queue, pa, 1, 0, 12, a.as_ptr() as *const c_void, 0, std::ptr::null(), std::ptr::null_mut());
        (d.cl.wbuf)(d.queue, pb, 1, 0, 12, b2.as_ptr() as *const c_void, 0, std::ptr::null(), std::ptr::null_mut());
        let n: u32 = 3;
        (d.cl.sarg)(k, 0, 8, &pa as *const usize as *const c_void);
        (d.cl.sarg)(k, 1, 8, &pb as *const usize as *const c_void);
        (d.cl.sarg)(k, 2, 8, &po as *const usize as *const c_void);
        (d.cl.sarg)(k, 3, 4, &n as *const u32 as *const c_void);
        let g = [3usize];
        let r = (d.cl.ndr)(d.queue, k, 1, std::ptr::null(), g.as_ptr(), std::ptr::null(), 0, std::ptr::null(), std::ptr::null_mut());
        let s = (d.cl.finish)(d.queue);
        log.push_str(&juv_rt::terr!("ndr={r} end={s} ", "ndr={r} fin={s} "));
        let mut out = [0f32; 3];
        (d.cl.rbuf)(d.queue, po, 1, 0, 12, out.as_mut_ptr() as *mut c_void, 0, std::ptr::null(), std::ptr::null_mut());
        log.push_str(&format!("out={:?}", out));
        (d.cl.rmem)(pa);
        (d.cl.rmem)(pb);
        (d.cl.rmem)(po);
        (d.cl.rker)(k);
        (d.cl.rprog)(prog);
    }
    log
}
