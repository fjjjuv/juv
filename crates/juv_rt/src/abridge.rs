//! Pont fichier natif↔Java (Android zero-config) — même mécanisme
//! éprouvé que `.juv_perms` (N62). Le `JuvActivity` généré a un
//! thread watcher qui lit `.juv_bridge_req`, exécute l'op côté Java
//! (dialogue de permission, `HttpURLConnection`) et pose
//! `.juv_bridge_resp`. Format multi-lignes, zéro échappement :
//!
//! ```text
//! .juv_bridge_req  :  <id>\n<op>\n<payload brut>
//! .juv_bridge_resp :  <id>\n<ok|err>\n<payload brut>
//! ```
//!
//! Écritures atomiques (`.tmp`+`rename`). `call` = bloquant,
//! sérialisé. `emit_out` = sens unique : `.juv_bridge_out`
//! append-only, pompé par la console WebView.

use std::path::Path;
#[cfg(target_os = "android")]
use std::path::PathBuf;
use std::sync::Mutex;

/// Une op à la fois — le slot fichier est unique.
static LOCK: Mutex<()> = Mutex::new(());
static ID: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(1);

/// Requête bloquante vers le watcher Java → payload de la réponse.
/// `Err` sur timeout / io (resp `err` = payload = message).
pub fn call(dir: &Path, op: &str, payload: &str, timeout_ms: u64) -> Result<String, String> {
    let _g = LOCK.lock().unwrap();
    let id = ID.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let tmp = dir.join(".juv_bridge_req.tmp");
    let req = dir.join(".juv_bridge_req");
    std::fs::write(&tmp, format!("{id}\n{op}\n{payload}"))
        .and_then(|()| std::fs::rename(&tmp, &req))
        .map_err(|e| crate::terr!("bridge: req write: {e}", "pont : écriture req : {e}"))?;
    let resp = dir.join(".juv_bridge_resp");
    let deadline = std::time::Instant::now() + std::time::Duration::from_millis(timeout_ms);
    loop {
        if let Ok(s) = std::fs::read_to_string(&resp) {
            let mut it = s.splitn(3, '\n');
            let (rid, st, pay) = (
                it.next().unwrap_or("").trim(),
                it.next().unwrap_or("").trim(),
                it.next().unwrap_or(""),
            );
            if rid == id.to_string() {
                let _ = std::fs::remove_file(&resp);
                return if st == "ok" {
                    Ok(pay.to_string())
                } else {
                    Err(pay.trim().to_string())
                };
            }
        }
        if std::time::Instant::now() >= deadline {
            return Err(crate::terr!("bridge: no answer ({op})", "pont : pas de réponse ({op})"));
        }
        std::thread::sleep(std::time::Duration::from_millis(30));
    }
}

/// `{JUV_APP_DIR}` — posé par `juv_app_start` (juv_ffi).
#[cfg(target_os = "android")]
fn app_dir() -> Option<PathBuf> {
    std::env::var("JUV_APP_DIR").ok().map(PathBuf::from)
}

/// `ask_permission` → vrai dialogue Android mid-app (`perm` op) ;
/// `None` = pont indisponible → le caller retombe sur `.juv_perms`.
#[cfg(target_os = "android")]
pub fn perm(n: &str) -> Option<bool> {
    call(&app_dir()?, "perm", n, 120_000)
        .ok()
        .map(|p| matches!(p.trim(), "1" | "true"))
}

/// `http_get`/`http_post` → `HttpURLConnection` Java (HTTPS/certs
/// offerts par la plateforme — zéro lib embarquée, N60).
/// Payload req : `METHOD\nurl\nbody` ; resp : `code\nbody`.
#[cfg(target_os = "android")]
pub fn http(method: &str, u: &crate::httpfns::Url, body: Option<&str>) -> Result<crate::RtValue, String> {
    let d = app_dir()
        .ok_or(crate::terr!("bridge: JUV_APP_DIR missing", "pont : JUV_APP_DIR absent"))?;
    let pay = format!(
        "{method}\n{}://{}:{}{}\n{}",
        if u.tls { "https" } else { "http" },
        u.host,
        u.port,
        u.path,
        body.unwrap_or("")
    );
    let s = call(&d, "http", &pay, 30_000)?;
    let mut it = s.splitn(2, '\n');
    let code = it.next().unwrap_or("0").trim().parse::<i64>().unwrap_or(0);
    Ok(crate::httpfns::resp(
        code,
        it.next().unwrap_or("").as_bytes().to_vec(),
    ))
}

/// `print()` → pompe console `.juv_bridge_out` (N61) — append-only.
#[cfg(target_os = "android")]
pub fn emit_out(line: &str) {
    use std::io::Write;
    if let Some(d) = app_dir() {
        if let Ok(mut f) = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(d.join(".juv_bridge_out"))
        {
            let _ = writeln!(f, "{line}");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    /// Pont de bout en bout, watcher simulé : un thread répond
    /// « ok\npong » à chaque req posée — vérifie le protocole
    /// (tmp+rename, id, resp consommée).
    #[test]
    fn req_resp_roundtrip() {
        let d = std::env::temp_dir().join(format!("juvbrg{}", std::process::id()));
        std::fs::create_dir_all(&d).unwrap();
        let dw = d.clone();
        let t = std::thread::spawn(move || {
            for _ in 0..200 {
                if let Ok(s) = std::fs::read_to_string(dw.join(".juv_bridge_req")) {
                    let id = s.split('\n').next().unwrap_or("").to_string();
                    std::fs::write(dw.join(".juv_bridge_resp"), format!("{id}\nok\npong")).unwrap();
                    std::fs::remove_file(dw.join(".juv_bridge_req")).ok();
                    return;
                }
                std::thread::sleep(std::time::Duration::from_millis(10));
            }
        });
        let r = call(&d, "ping", "", 5_000);
        t.join().unwrap();
        assert_eq!(r.as_deref(), Ok("pong"));
        assert!(!d.join(".juv_bridge_resp").exists());
    }

    /// Pas de watcher → timeout nommé, pas de blocage infini.
    #[test]
    fn call_timeout_named() {
        let d = std::env::temp_dir().join(format!("juvbrgt{}", std::process::id()));
        std::fs::create_dir_all(&d).unwrap();
        assert!(call(&d, "ping", "", 200).is_err());
    }
}
