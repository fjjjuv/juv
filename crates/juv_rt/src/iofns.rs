//! Builtins I/O : fichiers, variables d'env, args du script.

use crate::RtValue;

pub const IO_FNS: &[&str] = &[
    "read_file", "write_file", "append_file", "read_lines",
    "exists", "env_var", "sys_args", "eprint",
    "now", "clock", "sleep",
];

/// Args after `--`: `juv run f.juv -- a b`.
static SCRIPT_ARGS: std::sync::Mutex<Vec<String>> = std::sync::Mutex::new(Vec::new());

pub fn set_script_args(a: Vec<String>) {
    *SCRIPT_ARGS.lock().unwrap() = a;
}

/// Current Unix seconds (shared with `sysfns::date`).
pub fn now_secs() -> f64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs_f64())
        .unwrap_or(0.0)
}

/// Deadline probe set by juv_eval (`timeout` DX.2) — blocking
/// builtins poll between their wait slices.
static DHOOK: std::sync::OnceLock<fn() -> bool> = std::sync::OnceLock::new();

pub fn set_dhook(f: fn() -> bool) {
    let _ = DHOOK.set(f);
}

/// `true` if the `timeout` deadline has passed.
pub fn deadline_hit() -> bool {
    DHOOK.get().map(|f| f()).unwrap_or(false)
}

/// Standard error when the deadline is reached.
pub fn deadline_err() -> String {
    "délai dépassé (timeout)".into()
}

fn one_path(name: &str, args: &[RtValue]) -> Result<String, String> {
    match args {
        [RtValue::Str(p)] => Ok(p.clone()),
        [v] => Err(crate::terr!("{name} expects str, not {}", "{name} attend str, pas {}", v.type_name())),
        _ => Err(crate::terr!("{name} expects 1 arg, got {}", "{name} attend 1 arg, reçu {}", args.len())),
    }
}

pub fn call_io(name: &str, args: &[RtValue]) -> Result<RtValue, String> {
    match name {
        "read_file" => {
            let p = one_path(name, args)?;
            std::fs::read_to_string(&p)
                .map(RtValue::Str)
                .map_err(|e| format!("read_file({p}): {e}"))
        }
        "write_file" | "append_file" => match args {
            [RtValue::Str(p), RtValue::Str(s)] => {
                let r = if name == "write_file" {
                    std::fs::write(p, s)
                } else {
                    std::fs::OpenOptions::new()
                        .create(true)
                        .append(true)
                        .open(p)
                        .and_then(|mut f| std::io::Write::write_all(&mut f, s.as_bytes()))
                };
                r.map(|_| RtValue::None).map_err(|e| format!("{name}({p}): {e}"))
            }
            [_, v] => Err(crate::terr!("{name} expects (str, str), got {}", "{name} attend (str, str), reçu {}", v.type_name())),
            _ => Err(crate::terr!("{name} expects 2 args, got {}", "{name} attend 2 args, reçu {}", args.len())),
        },
        "read_lines" => {
            let p = one_path(name, args)?;
            let s = std::fs::read_to_string(&p)
                .map_err(|e| format!("read_lines({p}): {e}"))?;
            let ls: Vec<RtValue> =
                s.lines().map(|l| RtValue::Str(l.into())).collect();
            Ok(RtValue::list(ls))
        }
        "exists" => {
            let p = one_path(name, args)?;
            Ok(RtValue::Bool(std::path::Path::new(&p).exists()))
        }
        // `env_var(k)` / `env_var(k, défaut)` — `os.getenv` Python.
        "env_var" => {
            let n = match args.first() {
                Some(RtValue::Str(p)) => p.clone(),
                Some(v) => return Err(crate::terr!("env_var expects str, not {}", "env_var attend str, pas {}", v.type_name())),
                None => return Err(crate::terr!("env_var expects 1-2 args", "env_var attend 1-2 args")),
            };
            match std::env::var(&n) {
                Ok(v) => Ok(RtValue::Str(v)),
                Err(_) => Ok(args.get(1).cloned().unwrap_or(RtValue::None)),
            }
        }
        "sys_args" => {
            let a: Vec<RtValue> = SCRIPT_ARGS
                .lock()
                .unwrap()
                .iter()
                .map(|s| RtValue::Str(s.clone()))
                .collect();
            Ok(RtValue::list(a))
        }
        "eprint" => {
            let parts: Vec<String> = args.iter().map(|a| format!("{a}")).collect();
            eprintln!("{}", parts.join(" "));
            Ok(RtValue::None)
        }
        // `now()` — secondes Unix (float) ; `clock()` — mono µs-approx
        "now" => Ok(RtValue::Float(now_secs())),
        "clock" => {
            // Instant isn't serializable: stable arbitrary base
            // (duration since process launch).
            static T0: std::sync::OnceLock<std::time::Instant> =
                std::sync::OnceLock::new();
            let t0 = T0.get_or_init(std::time::Instant::now);
            Ok(RtValue::Float(t0.elapsed().as_secs_f64()))
        }
        // `sleep(ms)` — sleeps n milliseconds in 50ms slices
        // (polls the `timeout` deadline — interruptible, DX.2).
        "sleep" => match args {
            [RtValue::Int(ms)] => {
                let mut left = (*ms).max(0) as u64;
                while left > 0 {
                    if deadline_hit() {
                        return Err(deadline_err());
                    }
                    let slice = left.min(50);
                    std::thread::sleep(std::time::Duration::from_millis(slice));
                    left -= slice;
                }
                if deadline_hit() {
                    return Err(deadline_err());
                }
                Ok(RtValue::None)
            }
            [v] => Err(crate::terr!("sleep expects int, not {}", "sleep attend int, pas {}", v.type_name())),
            _ => Err(crate::terr!("sleep expects 1 arg, got {}", "sleep attend 1 arg, reçu {}", args.len())),
        }
        _ => Err(crate::terr!("unknown io: {name}", "io inconnu: {name}")),
    }
}
