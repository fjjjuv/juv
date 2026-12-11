//! Moteur Metal — init (probe + libs MSL via `mtlh`), buffers
//! in `Shared` mode (CPU-visible → `[buf contents]` readback,
//! zero copy on Apple unified memory), encoder/commit/wait.
//! `None` everywhere on failure → the caller falls back to CPU.

use super::mtl::{self, Mt};
use super::mtlh;
use super::mtlsrc;
use std::ffi::c_void;

/// Device ready + compiled libs (`lib64` = 0 if fp64 refused).
pub struct MtlDev {
    pub d: Mt,
    pub lib32: usize,
    pub lib64: usize,
}

/// Probe + build of the 2 sources. `None` = no Metal.
pub fn init() -> Option<MtlDev> {
    let d = mtl::probe()?;
    let lib32 = mtlh::lib(&d, mtlsrc::SRC32)?;
    let lib64 = mtlh::lib(&d, mtlsrc::SRC64).unwrap_or(0);
    Some(MtlDev { d, lib32, lib64 })
}

/// Launches `lib/name`: `ins` = buffers copied H→D, `osize` =
/// output size, `extra` = scalar args `setBytes:` at
/// indices `ins.len()+1+j`. Return = bytes read via `contents`.
pub fn run1(
    dv: &MtlDev,
    lib: usize,
    name: &str,
    ins: &[&[u8]],
    osize: usize,
    extra: &[(usize, *const c_void)],
    nthr: usize,
) -> Option<Vec<u8>> {
    let o = &dv.d.o;
    unsafe {
        let pp = (o.pp)(); // autoreleasepool for the encoder/cb
        let r = go(&dv.d, lib, name, ins, osize, extra, nthr);
        (o.po)(pp);
        r
    }
}

fn go(
    d: &Mt,
    lib: usize,
    name: &str,
    ins: &[&[u8]],
    osize: usize,
    extra: &[(usize, *const c_void)],
    nthr: usize,
) -> Option<Vec<u8>> {
    let o = &d.o;
    unsafe {
        let p = mtlh::pso(d, lib, name)?;
        let bufs: Vec<usize> = ins
            .iter()
            .map(|b| {
                o.s3(
                    d.dev,
                    o.sel("newBufferWithBytes:length:options:"),
                    b.as_ptr() as usize,
                    b.len(),
                    0, // MTLResourceStorageModeShared
                )
            })
            .collect();
        let ob =
            o.s2(d.dev, o.sel("newBufferWithLength:options:"), osize, 0);
        let ok = ob != 0 && bufs.iter().all(|&x| x != 0);
        let mut out = None;
        if ok {
            let cb = o.s0(d.queue, o.sel("commandBuffer"));
            let en = o.s0(cb, o.sel("computeCommandEncoder"));
            o.s1(en, o.sel("setComputePipelineState:"), p);
            for (i, &b) in
                bufs.iter().chain(std::iter::once(&ob)).enumerate()
            {
                o.s3(en, o.sel("setBuffer:offset:atIndex:"), b, 0, i);
            }
            for (j, &(sz, pt)) in extra.iter().enumerate() {
                o.s3(
                    en,
                    o.sel("setBytes:length:atIndex:"),
                    pt as usize,
                    sz,
                    bufs.len() + 1 + j,
                );
            }
            let tg = nthr.clamp(1, 256);
            let g = nthr.div_ceil(tg);
            o.sz2(
                en,
                o.sel("dispatchThreadgroups:threadsPerThreadgroup:"),
                [g, 1, 1],
                [tg, 1, 1],
            );
            o.s0(en, o.sel("endEncoding"));
            o.s0(cb, o.sel("commit"));
            o.s0(cb, o.sel("waitUntilCompleted"));
            let cp = o.s0(ob, o.sel("contents"));
            if cp != 0 {
                let mut v = vec![0u8; osize];
                std::ptr::copy_nonoverlapping(
                    cp as *const u8,
                    v.as_mut_ptr(),
                    osize,
                );
                out = Some(v);
            }
        }
        for b in bufs.iter().chain(std::iter::once(&ob)) {
            o.rel(*b);
        }
        out
    }
}
