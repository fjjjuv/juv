//! Pilier CUDA — API pilote NVIDIA (`nvcuda.dll` / `libcuda.so`)
//! résolue via `sysdl`, zéro crate. Le device retenu expose sa
//! compute-capability : `f64` exige CC ≥ 1.3 (GeForce 210 = 1.2
//! → f32 seulement, fil f64 reste sur CPU).

use super::sysdl;
use std::ffi::c_void;
use std::path::Path;

macro_rules! p {
    ($l:expr, $n:literal) => {
        match super::sysdl::sym($l, $n) {
            x if x.is_null() => return None,
            x => unsafe { std::mem::transmute(x) },
        }
    };
}

/// PFNs CUDA Driver API — ABI `extern "C"` stable depuis CUDA 4.
pub struct Cu {
    pub init: unsafe extern "C" fn(u32) -> i32,
    pub ndev: unsafe extern "C" fn(*mut i32) -> i32,
    pub dev: unsafe extern "C" fn(*mut i32, i32) -> i32,
    pub dname: unsafe extern "C" fn(*mut u8, i32, i32) -> i32,
    pub dattr: unsafe extern "C" fn(*mut i32, i32, i32) -> i32,
    pub ctx: unsafe extern "C" fn(*mut usize, u32, i32) -> i32,
    pub mod_load: unsafe extern "C" fn(*mut usize, *const c_void) -> i32,
    pub mod_fn: unsafe extern "C" fn(*mut usize, usize, *const u8) -> i32,
    pub malloc: unsafe extern "C" fn(*mut u64, usize) -> i32,
    pub mfree: unsafe extern "C" fn(u64) -> i32,
    pub h2d: unsafe extern "C" fn(u64, *const c_void, usize) -> i32,
    pub d2h: unsafe extern "C" fn(*mut c_void, u64, usize) -> i32,
    pub launch: unsafe extern "C" fn(
        usize, u32, u32, u32, u32, u32, u32, u32, usize, *mut *mut c_void,
        *mut *mut c_void,
    ) -> i32,
    pub sync: unsafe extern "C" fn() -> i32,
    pub err_str: unsafe extern "C" fn(i32, *mut *const u8) -> i32,
}

/// Device retenu : PFNs + nom + CC (contexte lié au thread,
/// durée de vie = processus — jamais détruit explicitement).
pub struct Cuda {
    pub cu: Cu,
    pub name: String,
    pub cc_major: i32,
    pub cc_minor: i32,
}

/// Charge `nvcuda` + `cuInit` + premier device + contexte.
/// `None` = pas de CUDA (palier CPU, ou Vulkan tentera).
pub fn probe() -> Option<Cuda> {
    let h = ["nvcuda", "nvcuda.dll", "libcuda.so", "libcuda.so.1"]
        .iter()
        .find_map(|n| {
            let h = sysdl::open(&Path::new(n));
            (!h.is_null()).then_some(h)
        })?;
    let cu = Cu {
        init: p!(h, "cuInit"),
        ndev: p!(h, "cuDeviceGetCount"),
        dev: p!(h, "cuDeviceGet"),
        dname: p!(h, "cuDeviceGetName"),
        dattr: p!(h, "cuDeviceGetAttribute"),
        ctx: p!(h, "cuCtxCreate_v2"),
        mod_load: p!(h, "cuModuleLoadData"),
        mod_fn: p!(h, "cuModuleGetFunction"),
        malloc: p!(h, "cuMemAlloc_v2"),
        mfree: p!(h, "cuMemFree_v2"),
        h2d: p!(h, "cuMemcpyHtoD_v2"),
        d2h: p!(h, "cuMemcpyDtoH_v2"),
        launch: p!(h, "cuLaunchKernel"),
        sync: p!(h, "cuCtxSynchronize"),
        err_str: p!(h, "cuGetErrorString"),
    };
    unsafe {
        if (cu.init)(0) != 0 {
            return None;
        }
        let mut n = 0;
        if (cu.ndev)(&mut n) != 0 || n == 0 {
            return None;
        }
        let mut dev = 0;
        if (cu.dev)(&mut dev, 0) != 0 {
            return None;
        }
        let mut buf = [0u8; 256];
        let _ = (cu.dname)(buf.as_mut_ptr(), 255, dev);
        let name = String::from_utf8_lossy(&buf)
            .trim_end_matches('\0')
            .to_string();
        let attr = |a| {
            let mut v = 0;
            let _ = (cu.dattr)(&mut v, a, dev);
            v
        };
        let (cc_major, cc_minor) = (attr(75), attr(76));
        let mut ctx = 0usize;
        if (cu.ctx)(&mut ctx, 0, dev) != 0 {
            return None;
        }
        Some(Cuda { cu, name, cc_major, cc_minor })
    }
}

/// Message d'erreur pilote (debug ; `None` si non résoluble).
pub fn err_str(cu: &Cu, code: i32) -> String {
    unsafe {
        let mut p = std::ptr::null();
        if (cu.err_str)(code, &mut p) != 0 || p.is_null() {
            return format!("cuda err {code}");
        }
        let mut n = 0;
        while *p.add(n) != 0 {
            n += 1;
        }
        String::from_utf8_lossy(std::slice::from_raw_parts(p, n)).into_owned()
    }
}
