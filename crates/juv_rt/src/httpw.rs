//! Backend HTTP Windows — WinINet via `rdl` (DX.4), zéro crate.
//! `wininet.dll` ships with Windows → `http_*` works everywhere.

#![cfg(windows)]

use crate::httpfns::{resp, Url};
use crate::rdl;
use crate::RtValue;
use std::ffi::{c_char, c_void, CString};
use std::sync::OnceLock;

type H = *mut c_void;
type FnOpen = unsafe extern "system" fn(*const c_char, u32, *const c_char, *const c_char, u32) -> H;
type FnConn = unsafe extern "system" fn(H, *const c_char, u16, *const c_char, *const c_char, u32, u32, usize) -> H;
type FnReq = unsafe extern "system" fn(H, *const c_char, *const c_char, *const c_char, *const c_char, *const *const c_char, u32, usize) -> H;
type FnSend = unsafe extern "system" fn(H, *const c_char, u32, *const c_void, u32) -> i32;
type FnRead = unsafe extern "system" fn(H, *mut c_void, u32, *mut u32) -> i32;
type FnClose = unsafe extern "system" fn(H) -> i32;
type FnQuery = unsafe extern "system" fn(H, u32, *mut c_void, *mut u32, *mut u32) -> i32;

struct W {
    open: FnOpen,
    conn: FnConn,
    req: FnReq,
    send: FnSend,
    read: FnRead,
    close: FnClose,
    query: FnQuery,
}

unsafe impl Sync for W {}

static W: OnceLock<Result<W, &'static str>> = OnceLock::new();

fn w() -> Result<&'static W, &'static str> {
    W.get_or_init(|| {
        let h = rdl::open_first(&["wininet.dll"]).ok_or(crate::lang::t("wininet.dll missing", "wininet.dll absente"))?;
        macro_rules! p {
            ($n:literal, $t:ty) => {
                rdl::pfn(h, $n).map(|p| unsafe { std::mem::transmute::<*mut c_void, $t>(p) }).ok_or($n)?
            };
        }
        Ok(W {
            open: p!("InternetOpenA", FnOpen),
            conn: p!("InternetConnectA", FnConn),
            req: p!("HttpOpenRequestA", FnReq),
            send: p!("HttpSendRequestA", FnSend),
            read: p!("InternetReadFile", FnRead),
            close: p!("InternetCloseHandle", FnClose),
            query: p!("HttpQueryInfoA", FnQuery),
        })
    })
    .as_ref()
    .map_err(|e| *e)
}

const HTTP_QUERY_STATUS_CODE: u32 = 19;
const HTTP_QUERY_FLAG_NUMBER: u32 = 0x2000_0000;
const FLAG_SECURE: u32 = 0x0080_0000;
const FLAG_RELOAD: u32 = 0x8000_0000;

fn cs(s: &str) -> CString {
    CString::new(s).unwrap_or_else(|_| CString::new("").unwrap())
}

/// Full request → {code, body} dict or named error.
pub fn req(method: &str, u: &Url, body: Option<&str>) -> Result<RtValue, String> {
    let w = w().map_err(|e| format!("http: {e}"))?;
    unsafe {
        let ses = (w.open)(cs("juv").as_ptr(), 1, std::ptr::null(), std::ptr::null(), 0);
        if ses.is_null() {
            return Err("http: InternetOpen a échoué".into());
        }
        let cn = (w.conn)(ses, cs(&u.host).as_ptr(), u.port, std::ptr::null(), std::ptr::null(), 3, 0, 0);
        if cn.is_null() {
            let e = werr();
            (w.close)(ses);
            return Err(crate::terr!("http: cannot connect to {}:{} ({})", "http: connexion {}:{} impossible ({})", u.host, u.port, e));
        }
        let fl = FLAG_RELOAD | if u.tls { FLAG_SECURE } else { 0 };
        let rq = (w.req)(cn, cs(method).as_ptr(), cs(&u.path).as_ptr(), std::ptr::null(), std::ptr::null(), std::ptr::null(), fl, 0);
        if rq.is_null() {
            (w.close)(cn);
            (w.close)(ses);
            return Err("http: HttpOpenRequest a échoué".into());
        }
        let (bptr, blen) = body.map(|b| (b.as_ptr() as *const c_void, b.len() as u32)).unwrap_or((std::ptr::null(), 0));
        let hdr = if body.is_some() { "Content-Type: text/plain\r\n" } else { "" };
        if (w.send)(rq, cs(hdr).as_ptr(), hdr.len() as u32, bptr, blen) == 0 {
            let e = werr();
            (w.close)(rq);
            (w.close)(cn);
            (w.close)(ses);
            return Err(crate::terr!("http: request send refused ({})", "http: envoi de la requête refusé ({})", e));
        }
        let mut code: u32 = 0;
        let (mut n, mut idx) = (4u32, 0u32);
        (w.query)(rq, HTTP_QUERY_STATUS_CODE | HTTP_QUERY_FLAG_NUMBER, &mut code as *mut u32 as *mut c_void, &mut n, &mut idx);
        let mut body = Vec::new();
        let mut buf = [0u8; 8192];
        loop {
            let mut got = 0u32;
            if (w.read)(rq, buf.as_mut_ptr() as *mut c_void, buf.len() as u32, &mut got) == 0 {
                let e = werr();
                (w.close)(rq);
                (w.close)(cn);
                (w.close)(ses);
                return Err(crate::terr!("http: response read interrupted ({})", "http: lecture de la réponse interrompue ({})", e));
            }
            if got == 0 {
                break;
            }
            body.extend_from_slice(&buf[..got as usize]);
        }
        (w.close)(rq);
        (w.close)(cn);
        (w.close)(ses);
        Ok(resp(code as i64, body))
    }
}

/// `GetLastError` + nom WinINet courant → `code N (nom)`.
fn werr() -> String {
    let c = std::io::Error::last_os_error().raw_os_error().unwrap_or(0);
    let n = match c {
        12002 => "timeout",
        12005 | 12006 => "URL invalide",
        12007 => "DNS/résolution impossible",
        12029 => "connexion impossible",
        12152 => "réponse invalide",
        12157 => "TLS/SSL",
        _ => "",
    };
    if n.is_empty() {
        format!("code {c}")
    } else {
        format!("code {c} ({n})")
    }
}
