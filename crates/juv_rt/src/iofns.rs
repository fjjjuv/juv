//! Builtins I/O : fichiers, variables d'env, args du script.

use crate::RtValue;

pub const IO_FNS: &[&str] = &[
    "read_file", "write_file", "append_file", "read_lines",
    "exists", "env_var", "sys_args", "eprint",
    "now", "clock", "sleep",
];

/// Args passés après `--` : `juv run f.juv -- a b`.
static SCRIPT_ARGS: std::sync::Mutex<Vec<String>> = std::sync::Mutex::new(Vec::new());

pub fn set_script_args(a: Vec<String>) {
    *SCRIPT_ARGS.lock().unwrap() = a;
}

fn one_path(name: &str, args: &[RtValue]) -> Result<String, String> {
    match args {
        [RtValue::Str(p)] => Ok(p.clone()),
        [v] => Err(format!("{name} attend str, pas {}", v.type_name())),
        _ => Err(format!("{name} attend 1 arg, reçu {}", args.len())),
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
            [_, v] => Err(format!("{name} attend (str, str), reçu {}", v.type_name())),
            _ => Err(format!("{name} attend 2 args, reçu {}", args.len())),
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
        "env_var" => {
            let n = one_path(name, args)?;
            match std::env::var(&n) {
                Ok(v) => Ok(RtValue::Str(v)),
                Err(_) => Ok(RtValue::None),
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
        "now" => {
            let t = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_secs_f64())
                .unwrap_or(0.0);
            Ok(RtValue::Float(t))
        }
        "clock" => {
            // Instant n'est pas sérialisable : base arbitraire stable
            // (durée depuis le lancement du processus).
            static T0: std::sync::OnceLock<std::time::Instant> =
                std::sync::OnceLock::new();
            let t0 = T0.get_or_init(std::time::Instant::now);
            Ok(RtValue::Float(t0.elapsed().as_secs_f64()))
        }
        // `sleep(ms)` — dort n millisecondes, retourne none
        "sleep" => match args {
            [RtValue::Int(ms)] => {
                std::thread::sleep(std::time::Duration::from_millis(
                    (*ms).max(0) as u64,
                ));
                Ok(RtValue::None)
            }
            [v] => Err(format!("sleep attend int, pas {}", v.type_name())),
            _ => Err(format!("sleep attend 1 arg, reçu {}", args.len())),
        }
        _ => Err(format!("io inconnu: {name}")),
    }
}
