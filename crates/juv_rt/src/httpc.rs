//! Backend HTTP Unix — libcurl via `rdl` (DX.4), zéro crate.
//! Probe: `libcurl.so`/`libcurl.so.4`; absent → named error.

#![cfg(not(any(windows, target_os = "android")))]

use crate::httpfns::{resp, Url};
use crate::rdl;
use crate::RtValue;
use std::ffi::{c_char, c_void, CString};
use std::sync::OnceLock;

type Curl = *mut c_void;
type FnInit = unsafe extern "C" fn() -> Curl;
type FnSet = unsafe extern "C" fn(Curl, u32, *mut c_void) -> i32;
type FnPerf = unsafe extern "C" fn(Curl) -> i32;
type FnClean = unsafe extern "C" fn(Curl);
type FnInfo = unsafe extern "C" fn(Curl, u32, *mut c_void) -> i32;

struct C {
    init: FnInit,
    set: FnSet,
    perf: FnPerf,
    clean: FnClean,
    info: FnInfo,
}

unsafe impl Sync for C {}

static C: OnceLock<Result<C, String>> = OnceLock::new();

fn c() -> Result<&'static C, String> {
    C.get_or_init(|| {
        let h = rdl::open_first(&["libcurl.so", "libcurl.so.4", "libcurl.dylib"])
            .ok_or(crate::terr!("libcurl missing (install libcurl or use wget)", "libcurl absente (installez libcurl ou utilisez wget)"))?;
        macro_rules! p {
            ($n:literal, $t:ty) => {
                rdl::pfn(h, $n).map(|p| unsafe { std::mem::transmute::<*mut c_void, $t>(p) }).ok_or($n)?
            };
        }
        Ok(C {
            init: p!("curl_easy_init", FnInit),
            set: p!("curl_easy_setopt", FnSet),
            perf: p!("curl_easy_perform", FnPerf),
            clean: p!("curl_easy_cleanup", FnClean),
            info: p!("curl_easy_getinfo", FnInfo),
        })
    })
    .as_ref()
    .map_err(|e| e.clone())
}

const CURLOPT_URL: u32 = 10002;
const CURLOPT_WRITEDATA: u32 = 10001;
const CURLOPT_WRITEFUNCTION: u32 = 20011;
const CURLOPT_POSTFIELDS: u32 = 10015;
const CURLOPT_POSTFIELDSIZE: u32 = 60;
const CURLOPT_RESPONSE_CODE: u32 = 0x200000 + 2;

/// Write callback → accumulates into a Vec<u8> (userdata).
unsafe extern "C" fn eat(p: *mut c_char, sz: usize, n: usize, u: *mut c_void) -> usize {
    let v = &mut *(u as *mut Vec<u8>);
    v.extend_from_slice(std::slice::from_raw_parts(p as *const u8, sz * n));
    sz * n
}

pub fn req(method: &str, u: &Url, body: Option<&str>) -> Result<RtValue, String> {
    let c = c().map_err(|e| format!("http: {e}"))?;
    unsafe {
        let h = (c.init)();
        if h.is_null() {
            return Err(crate::terr!("http: curl_easy_init failed", "http: curl_easy_init a échoué"));
        }
        let url = CString::new(format!(
            "{}://{}:{}{}",
            if u.tls { "https" } else { "http" },
            u.host,
            u.port,
            u.path
        ))
        .unwrap();
        let mut data: Vec<u8> = Vec::new();
        (c.set)(h, CURLOPT_URL, url.as_ptr() as *mut c_void);
        (c.set)(h, CURLOPT_WRITEFUNCTION, eat as *mut c_void);
        (c.set)(h, CURLOPT_WRITEDATA, &mut data as *mut Vec<u8> as *mut c_void);
        if let Some(b) = body {
            let _ = method;
            let bb = CString::new(b).unwrap();
            (c.set)(h, CURLOPT_POSTFIELDS, bb.as_ptr() as *mut c_void);
            (c.set)(h, CURLOPT_POSTFIELDSIZE, b.len() as *mut c_void);
        }
        let rc = (c.perf)(h);
        let mut code: i64 = 0;
        (c.info)(h, CURLOPT_RESPONSE_CODE, &mut code as *mut i64 as *mut c_void);
        (c.clean)(h);
        if rc != 0 {
            let n = match rc {
                3 => " (URL malformée)",
                6 => " (DNS/résolution impossible)",
                7 => " (connexion impossible)",
                28 => " (timeout)",
                35 => " (TLS/SSL)",
                _ => "",
            };
            return Err(crate::terr!("http: request refused (curl err {rc}{n})", "http: requête refusée (curl err {rc}{n})"));
        }
        Ok(resp(code, data))
    }
}
