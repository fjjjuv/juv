//! `juv metrics <file.juv>` — Juv-870 : exécute puis mesure la
//! consommation réelle (pic RSS, temps CPU user/kernel, wall) —
//! doctrine « optimiser en partant du bas » : chaque jalon publie
//! ses métriques sur l'i7-870.

use std::collections::BTreeMap;
use std::sync::Mutex;
use std::time::Instant;

/// Durées par phase (`load`/`cgen`/`eval`) — `cmd::run` les
/// enregistre toujours (un lock par phase, coût nul) ; `juv
/// metrics` les publie (bench par phase — optimiser en partant
/// du bas suppose de savoir OÙ le temps part).
static PHASES: Mutex<Option<BTreeMap<&'static str, u128>>> =
    Mutex::new(None);

/// Enregistre une phase (appel systématique dans `run`).
pub(crate) fn ph(name: &'static str, d: std::time::Duration) {
    *PHASES
        .lock()
        .unwrap()
        .get_or_insert_with(BTreeMap::new)
        .entry(name)
        .or_insert(0) += d.as_millis();
}

/// `load 12ms · cgen 403ms · eval 2104ms` (vide si rien mesuré).
fn ph_dump() -> String {
    let g = PHASES.lock().unwrap();
    g.as_ref()
        .map(|m| {
            m.iter()
                .map(|(k, v)| format!("{k} {v}ms"))
                .collect::<Vec<_>>()
                .join(" · ")
        })
        .unwrap_or_default()
}

#[repr(C)]
struct MemInfo {
    cb: u32,
    faults: u32,
    peak_rss: u64,
    rss: u64,
    _pad: [u64; 6],
}

#[cfg(windows)]
#[link(name = "psapi")]
extern "system" {
    fn GetProcessMemoryInfo(h: isize, p: *mut MemInfo, cb: u32) -> i32;
    fn GetProcessTimes(
        h: isize,
        c: *mut u64,
        e: *mut u64,
        k: *mut u64,
        u: *mut u64,
    ) -> i32;
    fn GetLastError() -> u32;
}

/// (pic_rss octets, cpu_user ms, cpu_kernel ms) — `None` hors Windows.
fn snap() -> Option<(u64, u64, u64)> {
    #[cfg(windows)]
    unsafe {
        let mut m = MemInfo {
            cb: std::mem::size_of::<MemInfo>() as u32,
            faults: 0,
            peak_rss: 0,
            rss: 0,
            _pad: [0; 6],
        };
        let (mut c, mut e, mut k, mut u) = (0u64, 0u64, 0u64, 0u64);
        if GetProcessMemoryInfo(-1, &mut m, m.cb) == 0 {
            eprintln!("[metrics] GetProcessMemoryInfo → {}", GetLastError());
            return None;
        }
        if GetProcessTimes(-1, &mut c, &mut e, &mut k, &mut u) == 0 {
            eprintln!("[metrics] GetProcessTimes → {}", GetLastError());
            return None;
        }
        return Some((m.peak_rss, u / 10_000, k / 10_000));
    }
    #[allow(unreachable_code)]
    None
}

/// `juv metrics <file.juv>` — exécute puis affiche les métriques.
pub fn metrics(path: Option<&String>) -> i32 {
    let Some(path) = path else {
        eprintln!("fichier .juv manquant");
        return 2;
    };
    let t = Instant::now();
    let code = crate::cmd::run(&[path.clone()]);
    let wall = t.elapsed();
    let phases = ph_dump();
    match snap() {
        Some((rss, u, k)) => eprintln!(
            "── juv-870 ── pic RSS: {:.1} Mio · cpu: {}ms (user {} + kernel {}) · wall: {}ms{}",
            rss as f64 / 1_048_576.0,
            u + k,
            u,
            k,
            wall.as_millis(),
            if phases.is_empty() { String::new() } else { format!(" │ {phases}") }
        ),
        None => eprintln!("── juv-870 ── wall: {}ms (RSS : Windows seul){}", wall.as_millis(),
            if phases.is_empty() { String::new() } else { format!(" │ {phases}") }),
    }
    code
}
