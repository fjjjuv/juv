//! Pilier OpenCL — `OpenCL.dll` ou DLL vendeur (`nvopencl64`,
//! `OpenCL64.dll` du DriverStore, `intelocl64`, `amdocl64`) via
//! `sysdl`, zéro crate. API 1.1 : la GeForce 210 (CC 1.2, sans
//! Vulkan ni JIT PTX) a un pilote OpenCL — c'est LE seul fil
//! GPU de cette machine.

use super::clfn::*;
use super::sysdl;
use std::ffi::c_void;
use std::path::Path;

/// Device OpenCL prêt : handles + nom + extensions (f64 ?).
pub struct Cld {
    pub cl: Cl,
    pub ctx: usize,
    pub queue: usize,
    pub dev: usize,
    pub name: String,
    pub exts: String,
}

/// Charge la lib + premier device GPU + ctx + queue.
/// `Err(étape)` nommée pour la sonde ; `probe()` = `ok()`.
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
        // Un stub ICD peut charger sans exporter les vrais cl* —
        // on exige la table complète avant de continuer.
        if let Some(cl) = load_pfns(h) {
            return probe_h(cl);
        }
    }
    Err(format!("lib/exports : aucune de {cands:?}"))
}

/// `None` = pas d'OpenCL (les piliers suivants tenteront).
pub fn probe() -> Option<Cld> {
    probe_d().ok()
}

/// Windows : chemins `*\OpenCL64.dll` sous le DriverStore
/// (`nv_dispi*`, `igdlh*`, `amdk*` — hash variable par machine).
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

/// Étapes internes une fois les PFNs résolus — erreurs nommées.
fn probe_h(cl: Cl) -> Result<Cld, String> {
    unsafe {
        let (mut pf, mut np) = (0usize, 0u32);
        if (cl.plats)(1, &mut pf, &mut np) != 0 || np == 0 {
            return Err("plateforme absente".into());
        }
        let (mut dev, mut nd) = (0usize, 0u32);
        if (cl.devs)(pf, CL_DEVICE_TYPE_GPU, 1, &mut dev, &mut nd) != 0
            || nd == 0
        {
            return Err("device GPU absent".into());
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
