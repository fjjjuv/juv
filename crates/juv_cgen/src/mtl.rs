//! Pilier Metal (macOS) — dlopen `Metal.framework` + `libobjc`
//! (`objc_msgSend` transmuté à la signature exacte de chaque
//! appel) : zéro crate, zéro toolchain — les sources MSL sont
//! compilées par le pilote (`newLibraryWithSource:`), comme
//! OpenCL. Hors macOS les libs sont absentes → `probe` = None
//! (abstention propre, jamais de panique) ; sur un vrai Mac
//! l'auto-validation CPU de `mtlops` tranche avant tout dispatch
//! — jamais de mauvais résultat possible.

use super::sysdl;
use std::ffi::CString;
use std::path::Path;

/// Pont Objective-C minimal — classes + sélecteurs + `msgSend`
/// brut. `msg` est un `usize` (Sync) transmuté par variante
/// selon l'arité réelle de chaque appel.
pub struct Obj {
    gc: unsafe extern "C" fn(*const u8) -> usize,
    sn: unsafe extern "C" fn(*const u8) -> usize,
    msg: usize,
    pub pp: unsafe extern "C" fn() -> usize, // objc_autoreleasePoolPush
    pub po: unsafe extern "C" fn(usize),     // objc_autoreleasePoolPop
}

impl Obj {
    /// Sélecteur par nom (`sel_registerName` dédupplique en
    /// interne — la résolution par appel reste peu coûteuse).
    pub fn sel(&self, n: &str) -> usize {
        let c = CString::new(n).unwrap();
        unsafe { (self.sn)(c.as_ptr() as *const u8) }
    }

    fn cls(&self, n: &str) -> usize {
        let c = CString::new(n).unwrap();
        unsafe { (self.gc)(c.as_ptr() as *const u8) }
    }

    pub unsafe fn s0(&self, o: usize, s: usize) -> usize {
        std::mem::transmute::<_, unsafe extern "C" fn(usize, usize) -> usize>(self.msg)(o, s)
    }
    pub unsafe fn s1(&self, o: usize, s: usize, a: usize) -> usize {
        std::mem::transmute::<_, unsafe extern "C" fn(usize, usize, usize) -> usize>(self.msg)(o, s, a)
    }
    pub unsafe fn s2(&self, o: usize, s: usize, a: usize, b: usize) -> usize {
        std::mem::transmute::<_, unsafe extern "C" fn(usize, usize, usize, usize) -> usize>(self.msg)(o, s, a, b)
    }
    pub unsafe fn s3(&self, o: usize, s: usize, a: usize, b: usize, c: usize) -> usize {
        std::mem::transmute::<_, unsafe extern "C" fn(usize, usize, usize, usize, usize) -> usize>(self.msg)(o, s, a, b, c)
    }
    /// `dispatchThreadgroups:threadsPerThreadgroup:` — 2×`MTLSize`
    /// ([usize;3]) passées par valeur.
    pub unsafe fn sz2(&self, o: usize, s: usize, a: [usize; 3], b: [usize; 3]) {
        std::mem::transmute::<_, unsafe extern "C" fn(usize, usize, [usize; 3], [usize; 3])>(self.msg)(o, s, a, b)
    }

    /// `NSString` depuis UTF-8 (+1 retenu — le caller `rel()`).
    pub unsafe fn ns(&self, s: &str) -> usize {
        let c = CString::new(s).unwrap();
        let o = self.s0(self.cls("NSString"), self.sel("alloc"));
        if o == 0 {
            return 0;
        }
        self.s1(o, self.sel("initWithUTF8String:"), c.as_ptr() as usize)
    }

    /// `[o release]` — équilibre les `new*`/`alloc` (+1).
    pub unsafe fn rel(&self, o: usize) {
        if o != 0 {
            self.s0(o, self.sel("release"));
        }
    }
}

/// Device Metal prêt : pont objc + device + queue + nom.
pub struct Mt {
    pub o: Obj,
    pub dev: usize,
    pub queue: usize,
    pub name: String,
}

/// Charge les libs + device défaut + queue. `Err(étape)` nommée
/// pour la sonde ; `probe()` = `ok()`. Hors macOS → Err dès
/// l'ouverture de `libobjc` (abstention propre).
pub fn probe_d() -> Result<Mt, String> {
    let objc = sysdl::open(Path::new("/usr/lib/libobjc.A.dylib"));
    if objc.is_null() {
        return Err("libobjc absente (hors macOS)".into());
    }
    let h = sysdl::open(Path::new(
        "/System/Library/Frameworks/Metal.framework/Metal",
    ));
    if h.is_null() {
        return Err("Metal.framework absent".into());
    }
    let m = |n| sysdl::sym(objc, n);
    let (gc, sn, msg, pp, po) = (
        m("objc_getClass"),
        m("sel_registerName"),
        m("objc_msgSend"),
        m("objc_autoreleasePoolPush"),
        m("objc_autoreleasePoolPop"),
    );
    if [gc, sn, msg, pp, po].iter().any(|p| p.is_null()) {
        return Err("exports objc incomplets".into());
    }
    let o = Obj {
        gc: unsafe { std::mem::transmute(gc) },
        sn: unsafe { std::mem::transmute(sn) },
        msg: msg as usize,
        pp: unsafe { std::mem::transmute(pp) },
        po: unsafe { std::mem::transmute(po) },
    };
    let cd = sysdl::sym(h, "MTLCreateSystemDefaultDevice");
    if cd.is_null() {
        return Err("MTLCreateSystemDefaultDevice absent".into());
    }
    unsafe {
        let create: unsafe extern "C" fn() -> usize =
            std::mem::transmute(cd);
        let dev = create();
        if dev == 0 {
            return Err("aucun GPU Metal par défaut".into());
        }
        let queue = o.s0(dev, o.sel("newCommandQueue"));
        if queue == 0 {
            return Err("command queue absente".into());
        }
        let nso = o.s0(dev, o.sel("name"));
        let name = if nso != 0 {
            let p = o.s0(nso, o.sel("UTF8String"));
            if p == 0 {
                String::new()
            } else {
                std::ffi::CStr::from_ptr(p as *const std::ffi::c_char)
                    .to_string_lossy()
                    .into_owned()
            }
        } else {
            String::new()
        };
        Ok(Mt { o, dev, queue, name })
    }
}

/// `None` = pas de Metal (les piliers suivants tenteront).
pub fn probe() -> Option<Mt> {
    probe_d().ok()
}
