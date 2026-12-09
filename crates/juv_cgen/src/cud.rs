//! Moteur CUDA — `cu::probe` + exige **CC ≥ 3.0** (le JIT PTX a
//! abandonné sm_1x depuis les pilotes 356+ ; la GeForce 210 = 1.2
//! s'abstient proprement → OpenCL prend le relais). Module PTX
//! unique (`cuptx::module`), launch `cuLaunchKernel` grille×256.

use super::cu::{self, Cuda};
use std::ffi::c_void;
use std::sync::OnceLock;

/// Contexte + module PTX chargé (toutes fonctions résolues).
pub struct CuDev {
    c: Cuda,
    m: usize,
}

static DEV: OnceLock<Option<CuDev>> = OnceLock::new();

fn dev() -> Option<&'static CuDev> {
    DEV.get_or_init(init).as_ref()
}

/// `None` = pas de CUDA ou CC < 3.0 (JIT sm_1x mort).
fn init() -> Option<CuDev> {
    let c = cu::probe()?;
    if c.cc_major < 3 {
        return None;
    }
    unsafe {
        let ptx = std::ffi::CString::new(super::cuptx::module()).ok()?;
        let mut m = 0usize;
        if (c.cu.mod_load)(&mut m, ptx.as_ptr() as *const c_void) != 0 {
            return None;
        }
        Some(CuDev { c, m })
    }
}

pub fn probe() -> bool {
    dev().is_some()
}

pub fn device_name() -> Option<String> {
    dev().map(|d| d.c.name.clone())
}

/// `kernel(name)` résolu dans le module — 0 = absent.
fn kern(dv: &CuDev, name: &str) -> usize {
    unsafe {
        let n = std::ffi::CString::new(name).unwrap();
        let mut f = 0usize;
        if (dv.c.cu.mod_fn)(&mut f, dv.m, n.as_ptr() as *const u8) != 0 {
            return 0;
        }
        f
    }
}

/// Lance `name` : `ins` H→D, `osize` octets D→H, `extra` = args
/// scalaires `(ptr, size)`, `nthr` threads (grille × bloc 256).
pub fn run(
    dv: &CuDev,
    name: &str,
    ins: &[&[u8]],
    osize: usize,
    extra: &[*const c_void],
    nthr: usize,
) -> Option<Vec<u8>> {
    let f = kern(dv, name);
    if f == 0 {
        return None;
    }
    unsafe {
        let mut mems = Vec::with_capacity(ins.len() + 1);
        for b in ins {
            let mut p = 0u64;
            if (dv.c.cu.malloc)(&mut p, b.len()) != 0 {
                mems.push(0);
                break;
            }
            (dv.c.cu.h2d)(p, b.as_ptr() as *const c_void, b.len());
            mems.push(p);
        }
        let mut po = 0u64;
        if mems.iter().all(|&m| m != 0) {
            if (dv.c.cu.malloc)(&mut po, osize) != 0 {
                po = 0;
            }
        }
        let mut params: Vec<*mut c_void> = mems
            .iter()
            .map(|m| m as *const u64 as *mut c_void)
            .collect();
        params.push(&mut po as *mut u64 as *mut c_void);
        params.extend(extra.iter().map(|p| *p as *mut c_void));
        let ok = po != 0 && {
            let g = ((nthr + 255) / 256) as u32;
            (dv.c.cu.launch)(
                f, g, 1, 1, 256, 1, 1, 0, 0, params.as_mut_ptr(),
                std::ptr::null_mut(),
            ) == 0
                && (dv.c.cu.sync)() == 0
        };
        let out = ok.then(|| {
            let mut v = vec![0u8; osize];
            (dv.c.cu.d2h)(v.as_mut_ptr() as *mut c_void, po, osize);
            v
        });
        for m in mems.iter().chain(std::iter::once(&po)) {
            if *m != 0 {
                (dv.c.cu.mfree)(*m);
            }
        }
        out
    }
}

/// Accès pour `cops` (entrées typées + auto-validation).
pub(super) fn dv() -> Option<&'static CuDev> {
    dev()
}
