//! Pilier OpenCL — `OpenCL.dll` ou DLL vendeur (`nvopencl64`,
//! `OpenCL64.dll` from the DriverStore, `intelocl64`, `amdocl64`) via
//! `sysdl`, zero crates. API 1.1: the GeForce 210 (CC 1.2, no
//! Vulkan or PTX JIT) has an OpenCL driver — the ONLY thread
//! GPU de cette machine.

use super::clfn::*;
use super::sysdl;
use std::ffi::c_void;
use std::path::Path;

/// OpenCL device ready: handles + name + extensions (f64?).
pub struct Cld {
    pub cl: Cl,
    pub ctx: usize,
    pub queue: usize,
    pub dev: usize,
    pub name: String,
    pub exts: String,
}

/// Loads the lib + first GPU device + ctx + queue.
/// Named `Err(step)` for the probe; `probe()` = `ok()`.
pub fn probe_d() -> Result<Cld, String> {
    let mut cands: Vec<String> = [
        "OpenCL.dll", "nvopencl.dll", "intelocl64.dll",
        "amdocl64.dll", "libOpenCL.so", "libOpenCL.so.1",
        "/System/Library/Frameworks/OpenCL.framework/OpenCL",
    ]
    .iter()
    .map(|s| s.to_string())
    .collect();
    cands.extend(driverstore_ocl());
    for n in &cands {
        let h = sysdl::open(&Path::new(n));
        if h.is_null() {
            continue;
        }
        // An ICD stub may load without exporting the real cl* —
        // we require the full table before continuing.
        if let Some(cl) = load_pfns(h) {
            return probe_h(cl);
        }
    }
    Err(juv_rt::terr!("lib/exports: none of {cands:?}", "lib/exports : aucune de {cands:?}"))
}

/// `None` = no OpenCL (the following pillars will try).
pub fn probe() -> Option<Cld> {
    probe_d().ok()
}

/// Windows: `*\OpenCL64.dll` paths under the DriverStore
/// (`nv_dispi*`, `igdlh*`, `amdk*` — hash varies per machine).
fn driverstore_ocl() -> Vec<String> {
    let base = Path::new(r"C:\Windows\System32\DriverStore\FileRepository");
    let mut out = Vec::new();
    let Ok(rd) = std::fs::read_dir(base) else {
        return out;
    };
    for d in rd.flatten() {
        for f in ["OpenCL64.dll", "OpenCL.dll"] {
            let p = d.path().join(f);
            if p.is_file() {
                out.push(p.to_string_lossy().into_owned());
            }
        }
    }
    out
}

/// Internal steps once the PFNs are resolved — named errors.
fn probe_h(cl: Cl) -> Result<Cld, String> {
    unsafe {
        let (mut pf, mut np) = (0usize, 0u32);
        if (cl.plats)(1, &mut pf, &mut np) != 0 || np == 0 {
            return Err(juv_rt::terr!("no platform", "plateforme absente"));
        }
        let (mut dev, mut nd) = (0usize, 0u32);
        if (cl.devs)(pf, CL_DEVICE_TYPE_GPU, 1, &mut dev, &mut nd) != 0
            || nd == 0
        {
            return Err(juv_rt::terr!("no GPU device", "device GPU absent"));
        }
        let info = |pn| -> String {
            let mut sz = 0usize;
            let _ = (cl.dinfo)(dev, pn, 0, std::ptr::null_mut(), &mut sz);
            let mut b = vec![0u8; sz];
            let _ =
                (cl.dinfo)(dev, pn, sz, b.as_mut_ptr() as *mut c_void, &mut sz);
            String::from_utf8_lossy(&b).trim_end_matches('\0').into()
        };
        let (name, exts) =
            (info(CL_DEVICE_NAME), info(CL_DEVICE_EXTENSIONS));
        let mut e = 0;
        let ctx = (cl.cctx)(
            std::ptr::null(), 1, &dev, std::ptr::null(),
            std::ptr::null_mut(), &mut e,
        );
        if ctx == 0 || e != 0 {
            return Err(format!("ctx e={e}"));
        }
        let queue = (cl.cqueue)(ctx, dev, 0, &mut e);
        if queue == 0 {
            return Err(format!("queue e={e}"));
        }
        Ok(Cld { cl, ctx, queue, dev, name, exts })
    }
}
