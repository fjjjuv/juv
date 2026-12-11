//! Pilier Metal (macOS) — dlopen `Metal.framework` + `libobjc`
//! (`objc_msgSend` transmuted to the exact signature of each
//! call): zero crates, zero toolchain — the MSL sources are
//! compiled by the driver (`newLibraryWithSource:`), like
//! OpenCL. Off macOS the libs are absent → `probe` = None
//! (clean abstention, never panic); on a real Mac
//! the `mtlops` CPU self-validation decides before any dispatch
//! — a wrong result is impossible.

use super::sysdl;
use std::ffi::CString;
use std::path::Path;

/// Minimal Objective-C bridge — classes + selectors + raw
/// `msgSend`. `msg` is a `usize` (Sync) transmuted per-variant
/// to each call's real arity.
pub struct Obj {
    gc: unsafe extern "C" fn(*const u8) -> usize,
    sn: unsafe extern "C" fn(*const u8) -> usize,
    msg: usize,
    pub pp: unsafe extern "C" fn() -> usize, // objc_autoreleasePoolPush
    pub po: unsafe extern "C" fn(usize),     // objc_autoreleasePoolPop
}

impl Obj {
    /// Selector by name (`sel_registerName` dedups internally
    /// — per-call resolution stays cheap).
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
    /// ([usize;3]) passed by value.
    pub unsafe fn sz2(&self, o: usize, s: usize, a: [usize; 3], b: [usize; 3]) {
        std::mem::transmute::<_, unsafe extern "C" fn(usize, usize, [usize; 3], [usize; 3])>(self.msg)(o, s, a, b)
    }

    /// `NSString` from UTF-8 (+1 retained — the caller `rel()`).
    pub unsafe fn ns(&self, s: &str) -> usize {
        let c = CString::new(s).unwrap();
        let o = self.s0(self.cls("NSString"), self.sel("alloc"));
        if o == 0 {
            return 0;
        }
        self.s1(o, self.sel("initWithUTF8String:"), c.as_ptr() as usize)
    }

    /// `[o release]` — balances the `new*`/`alloc` (+1).
    pub unsafe fn rel(&self, o: usize) {
        if o != 0 {
            self.s0(o, self.sel("release"));
        }
    }
}

/// Metal device ready: objc bridge + device + queue + name.
pub struct Mt {
    pub o: Obj,
    pub dev: usize,
    pub queue: usize,
    pub name: String,
}

/// Loads the libs + default device + queue. Named `Err(step)`
/// for the probe; `probe()` = `ok()`. Off macOS → Err from
/// the `libobjc` open (clean abstention).
pub fn probe_d() -> Result<Mt, String> {
    let objc = sysdl::open(Path::new("/usr/lib/libobjc.A.dylib"));
    if objc.is_null() {
        return Err(juv_rt::terr!("libobjc missing (non-macOS)", "libobjc absente (hors macOS)"));
    }
    let h = sysdl::open(Path::new(
        "/System/Library/Frameworks/Metal.framework/Metal",
    ));
    if h.is_null() {
        return Err(juv_rt::terr!("Metal.framework missing", "Metal.framework absent"));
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
        return Err(juv_rt::terr!("MTLCreateSystemDefaultDevice missing", "MTLCreateSystemDefaultDevice absent"));
    }
    unsafe {
        let create: unsafe extern "C" fn() -> usize =
            std::mem::transmute(cd);
        let dev = create();
        if dev == 0 {
            return Err(juv_rt::terr!("no default Metal GPU", "aucun GPU Metal par défaut"));
        }
        let queue = o.s0(dev, o.sel("newCommandQueue"));
        if queue == 0 {
            return Err(juv_rt::terr!("no command queue", "command queue absente"));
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

/// `None` = no Metal (the following pillars will try).
pub fn probe() -> Option<Mt> {
    probe_d().ok()
}
