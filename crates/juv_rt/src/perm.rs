//! Permissions unifiées + périphériques filaires (M9.3) —
//! `has_permission`/`ask_permission` routeur par OS, `wired_*`
//! (série/USB : `\\.\COMn` Windows, `/dev/tty*` Unix).

use crate::RtValue;
use std::collections::BTreeMap;
use std::io::{Read, Write};
use std::sync::{Mutex, OnceLock};

pub const PERM_FNS: &[&str] = &[
    "has_permission", "ask_permission",
    "wired_open", "wired_read", "wired_write", "wired_close",
];

/// Permissions sans barrière OS sur desktop : accordées d'office.
const FREE: &[&str] = &["stockage", "reseau", "notifications", "serial", "usb"];
/// Permissions qui exigent l'API de l'OS cible (hors desktop).
const GATED: &[&str] = &["camera", "micro", "gps", "gps_background", "bluetooth"];

fn known(n: &str) -> bool {
    FREE.contains(&n) || GATED.contains(&n)
}

/// Desktop : libre → accordé, gaté → refusé honnêtement (le
/// lanceur natif généré par `juv build` appelle l'API de l'OS).
fn grant(n: &str) -> bool {
    FREE.contains(&n)
}

/// Table de handles filaires (fichiers os : COMx, /dev/tty*).
fn wires() -> &'static Mutex<Vec<Option<std::fs::File>>> {
    static W: OnceLock<Mutex<Vec<Option<std::fs::File>>>> = OnceLock::new();
    W.get_or_init(|| Mutex::new(Vec::new()))
}

/// `COM3` → `\\.\COM3` ; `/dev/ttyUSB0`, `\\.\COM10` passent tels quels.
fn dev_path(p: &str) -> String {
    if cfg!(windows) && !p.starts_with(r"\\.\") && !p.starts_with('/')
        && p.chars().take(3).eq("COM".chars())
    {
        format!(r"\\.\{p}")
    } else {
        p.to_string()
    }
}

fn handle(args: &[RtValue], name: &str) -> Result<usize, String> {
    match args.first() {
        Some(RtValue::Int(h)) if *h >= 0 => Ok(*h as usize),
        Some(v) => Err(format!("{name} attend int, pas {}", v.type_name())),
        None => Err(format!("{name} attend un handle")),
    }
}

pub fn call_perm(name: &str, args: &[RtValue]) -> Result<RtValue, String> {
    match name {
        "has_permission" => match args {
            [RtValue::Str(n)] if known(n) => Ok(RtValue::Bool(grant(n))),
            [RtValue::Str(n)] => Err(format!("permission inconnue '{n}'")),
            [v] => Err(format!("has_permission attend str, pas {}", v.type_name())),
            _ => Err("has_permission attend 1 arg".into()),
        },
        "ask_permission" => match args {
            // Sur desktop rien à demander : réponse immédiate et
            // honnête (mobile : le lanceur généré appelle l'API OS).
            [RtValue::Str(n)] if known(n) => Ok(RtValue::Bool(grant(n))),
            [RtValue::Str(n)] => Err(format!("permission inconnue '{n}'")),
            [v] => Err(format!("ask_permission attend str, pas {}", v.type_name())),
            _ => Err("ask_permission attend 1 arg".into()),
        },
        "wired_open" => match args {
            [RtValue::Str(p)] => {
                let d = dev_path(p);
                let f = std::fs::OpenOptions::new()
                    .read(true)
                    .write(true)
                    .open(&d)
                    .map_err(|e| format!("wired_open({d}): {e}"))?;
                let mut w = wires().lock().unwrap();
                w.push(Some(f));
                Ok(RtValue::Int((w.len() - 1) as i64))
            }
            [v] => Err(format!("wired_open attend str, pas {}", v.type_name())),
            _ => Err("wired_open attend 1 arg".into()),
        },
        "wired_write" => match args {
            [_, RtValue::Str(s)] => {
                let h = handle(args, name)?;
                let mut w = wires().lock().unwrap();
                let Some(Some(f)) = w.get_mut(h) else {
                    return Err(format!("wired_write: handle {h} fermé"));
                };
                f.write_all(s.as_bytes())
                    .and_then(|_| f.flush())
                    .map(|_| RtValue::Int(s.len() as i64))
                    .map_err(|e| format!("wired_write: {e}"))
            }
            [_, v] => Err(format!("wired_write attend str, pas {}", v.type_name())),
            _ => Err("wired_write attend 2 args".into()),
        },
        "wired_read" => {
            let h = handle(args, name)?;
            let n = match args.get(1) {
                Some(RtValue::Int(n)) => (*n).max(0) as usize,
                _ => 256,
            };
            let mut w = wires().lock().unwrap();
            let Some(Some(f)) = w.get_mut(h) else {
                return Err(format!("wired_read: handle {h} fermé"));
            };
            let mut buf = vec![0u8; n];
            match f.read(&mut buf) {
                Ok(got) => {
                    buf.truncate(got);
                    Ok(RtValue::Str(String::from_utf8_lossy(&buf).into_owned()))
                }
                Err(e) => Err(format!("wired_read: {e}")),
            }
        }
        "wired_close" => {
            let h = handle(args, name)?;
            let mut w = wires().lock().unwrap();
            match w.get_mut(h) {
                Some(slot) => {
                    *slot = None;
                    Ok(RtValue::None)
                }
                None => Err(format!("wired_close: handle {h} inconnu")),
            }
        }
        _ => Err(format!("perm inconnu: {name}")),
    }
}

/// Table exportée pour `bgen` (juv_cli) — nom → catégorie.
pub fn perm_table() -> BTreeMap<&'static str, &'static str> {
    let mut m = BTreeMap::new();
    for n in FREE.iter().chain(GATED) {
        m.insert(*n, if FREE.contains(n) { "libre" } else { "gatee" });
    }
    m
}
