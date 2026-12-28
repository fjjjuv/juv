//! `wired_*` (serial/USB, M9.3) — os files: `\\.\COMn` Windows,
//! `/dev/tty*` Unix. Extrait de `perm.rs` (cap ≤150 lignes).

use crate::RtValue;
use std::io::{Read, Write};
use std::sync::{Mutex, OnceLock};

/// Wired handle table (os files: COMx, /dev/tty*).
fn wires() -> &'static Mutex<Vec<Option<std::fs::File>>> {
    static W: OnceLock<Mutex<Vec<Option<std::fs::File>>>> = OnceLock::new();
    W.get_or_init(|| Mutex::new(Vec::new()))
}

/// `COM3` → `\\.\COM3`; `/dev/ttyUSB0`, `\\.\COM10` pass through.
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
        Some(v) => Err(crate::terr!("{name} expects int, not {}", "{name} attend int, pas {}", v.type_name())),
        None => Err(crate::terr!("{name} expects a handle", "{name} attend un handle")),
    }
}

/// `wired_open/read/write/close` — branché depuis `perm::call_perm`.
pub fn call_wired(name: &str, args: &[RtValue]) -> Result<RtValue, String> {
    match name {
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
            [v] => Err(crate::terr!("wired_open expects str, not {}", "wired_open attend str, pas {}", v.type_name())),
            _ => Err(crate::terr!("wired_open expects 1 arg", "wired_open attend 1 arg")),
        },
        "wired_write" => match args {
            [_, RtValue::Str(s)] => {
                let h = handle(args, name)?;
                let mut w = wires().lock().unwrap();
                let Some(Some(f)) = w.get_mut(h) else {
                    return Err(crate::terr!("wired_write: handle {h} closed", "wired_write: handle {h} fermé"));
                };
                f.write_all(s.as_bytes())
                    .and_then(|_| f.flush())
                    .map(|_| RtValue::Int(s.len() as i64))
                    .map_err(|e| format!("wired_write: {e}"))
            }
            [_, v] => Err(crate::terr!("wired_write expects str, not {}", "wired_write attend str, pas {}", v.type_name())),
            _ => Err(crate::terr!("wired_write expects 2 args", "wired_write attend 2 args")),
        },
        "wired_read" => {
            let h = handle(args, name)?;
            let n = match args.get(1) {
                Some(RtValue::Int(n)) => (*n).max(0) as usize,
                _ => 256,
            };
            let mut w = wires().lock().unwrap();
            let Some(Some(f)) = w.get_mut(h) else {
                return Err(crate::terr!("wired_read: handle {h} closed", "wired_read: handle {h} fermé"));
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
                None => Err(crate::terr!("wired_close: unknown handle {h}", "wired_close: handle {h} inconnu")),
            }
        }
        _ => Err(crate::terr!("unknown wired: {name}", "wired inconnu: {name}")),
    }
}
