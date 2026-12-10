//! Notif passive de mise à jour — `~/.juv/update.flag` :
//! `{checked_unix}\n{latest_version}\n{exe_url}`. ≤1 fetch/24h,
//! une ligne stderr si plus récent — jamais bloquante.

use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

const DAY_S: u64 = 86_400;

fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

pub(crate) fn flag_path() -> Option<PathBuf> {
    std::env::var_os("USERPROFILE")
        .or_else(|| std::env::var_os("HOME"))
        .map(|h| PathBuf::from(h).join(".juv").join("update.flag"))
}

pub(crate) fn write_flag(latest: &str, exe: &str) {
    if let Some(p) = flag_path() {
        if let Some(d) = p.parent() {
            let _ = std::fs::create_dir_all(d);
        }
        let _ = std::fs::write(p, format!("{}\n{}\n{}", now(), latest, exe));
    }
}

fn flag_is_fresh() -> bool {
    flag_path()
        .and_then(|p| std::fs::read_to_string(p).ok())
        .and_then(|s| s.lines().next()?.parse::<u64>().ok())
        .is_some_and(|t| now().saturating_sub(t) < DAY_S)
}

/// Appelée au démarrage de run/repl/test/build : affiche le flag
/// connu sans réseau, puis rafraîchit si >24h (échecs ignorés).
pub fn passive_check() {
    let cur = env!("CARGO_PKG_VERSION");
    if let Some(p) = flag_path() {
        if let Ok(s) = std::fs::read_to_string(&p) {
            let mut it = s.lines();
            let _t = it.next();
            if let Some(v) = it.next() {
                if crate::upd::newer(v, cur) {
                    eprintln!(
                        "\x1b[33m[update]\x1b[0m juv {v} disponible (actuel {cur}) \
                         — `juv update --apply`"
                    );
                }
            }
        }
    }
    if flag_is_fresh() {
        return;
    }
    if let Ok((v, exe, _)) = crate::upd::latest() {
        write_flag(&v, &exe);
    }
}
