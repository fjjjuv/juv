//! HTTP sans crate (DX.4) — `http_get`/`http_post` → dict
//! {code, body}. Backend par OS : WinINet (wininet.dll) sous
//! Windows, libcurl dlopen ailleurs ; absent → erreur nommée.

use crate::RtValue;
use std::collections::BTreeMap;

pub const HTTP_FNS: &[&str] = &["http_get", "http_post"];

/// URL → (https?, hôte, port, chemin).
pub struct Url {
    pub tls: bool,
    pub host: String,
    pub port: u16,
    pub path: String,
}

pub fn parse_url(u: &str) -> Result<Url, String> {
    let (tls, rest) = if let Some(r) = u.strip_prefix("https://") {
        (true, r)
    } else if let Some(r) = u.strip_prefix("http://") {
        (false, r)
    } else {
        return Err(format!("url http(s) attendue : '{u}'"));
    };
    let (hp, path) = match rest.find('/') {
        Some(i) => (&rest[..i], &rest[i..]),
        None => (rest, "/"),
    };
    let (host, port) = match hp.rsplit_once(':') {
        Some((h, p)) if !h.is_empty() => {
            (h.to_string(), p.parse::<u16>().map_err(|_| format!("port invalide : '{hp}'"))?)
        }
        _ => (hp.to_string(), if tls { 443 } else { 80 }),
    };
    if host.is_empty() {
        return Err("url sans hôte".into());
    }
    Ok(Url { tls, host, port, path: path.to_string() })
}

/// dict {code:int, body:str}.
pub fn resp(code: i64, body: Vec<u8>) -> RtValue {
    let mut m = BTreeMap::new();
    m.insert(crate::RtKey::Str("code".into()), RtValue::Int(code));
    m.insert(
        crate::RtKey::Str("body".into()),
        RtValue::Str(String::from_utf8_lossy(&body).into_owned()),
    );
    RtValue::dict(m)
}

fn go(method: &str, url: &str, body: Option<&str>) -> Result<RtValue, String> {
    let u = parse_url(url)?;
    #[cfg(windows)]
    {
        crate::httpw::req(method, &u, body)
    }
    #[cfg(not(windows))]
    {
        crate::httpc::req(method, &u, body)
    }
}

pub fn call_http(name: &str, args: &[RtValue]) -> Result<RtValue, String> {
    match (name, args) {
        ("http_get", [RtValue::Str(u)]) => go("GET", u, None),
        ("http_post", [RtValue::Str(u), RtValue::Str(b)]) => go("POST", u, Some(b)),
        (_, [v, ..]) => Err(format!("{name} : mauvais type {}", v.type_name())),
        _ => Err(format!("{name} attend url str")),
    }
}
