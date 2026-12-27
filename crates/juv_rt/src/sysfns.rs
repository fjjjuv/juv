//! System builtins (DX.3) — `run_cmd`/`sh` (spawn → dict),
//! `date`/`fmt_time` (UTC, civil maison — zéro crate) et
//! `read_stdin` (whole stream).

use crate::RtValue;
use std::collections::BTreeMap;
use std::io::Read;
use std::process::Command;

pub const SYS_FNS: &[&str] = &[
    "run_cmd", "sh", "date", "fmt_time", "read_stdin", "exit",
];

/// dict {out, err, code}.
fn res(out: std::process::Output) -> RtValue {
    let mut m = BTreeMap::new();
    let put = |m: &mut BTreeMap<_, _>, k: &str, v: RtValue| {
        m.insert(crate::RtKey::Str(k.into()), v);
    };
    put(&mut m, "out", RtValue::Str(String::from_utf8_lossy(&out.stdout).into_owned()));
    put(&mut m, "err", RtValue::Str(String::from_utf8_lossy(&out.stderr).into_owned()));
    put(&mut m, "code", RtValue::Int(out.status.code().unwrap_or(-1) as i64));
    RtValue::dict(m)
}

fn spawn(exe: &str, args: &[String]) -> Result<RtValue, String> {
    let mut ch = Command::new(exe)
        .args(args)
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .spawn()
        .map_err(|e| format!("run_cmd({exe}): {e}"))?;
    // `try_wait` in slices → `timeout` deadline (DX.2): the
    // process is KILLED (real hard timeout, not cooperative).
    loop {
        match ch.try_wait() {
            Ok(Some(_)) => break,
            Ok(None) => {
                if crate::iofns::deadline_hit() {
                    let _ = ch.kill();
                    let _ = ch.wait();
                    return Err(crate::iofns::deadline_err());
                }
                std::thread::sleep(std::time::Duration::from_millis(10));
            }
            Err(e) => return Err(format!("run_cmd({exe}): {e}")),
        }
    }
    ch.wait_with_output()
        .map(res)
        .map_err(|e| format!("run_cmd({exe}): {e}"))
}

/// Jours → (année, mois, jour) — algorithme civil de Hinnant.
fn civil(z: i64) -> (i64, u64, u64) {
    let z = z + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097) as u64;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146_096) / 365;
    let y = yoe as i64 + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    (if m <= 2 { y + 1 } else { y }, m, d)
}

/// Unix seconds → "YYYY-MM-DD HH:MM:SS" (UTC — std has no
/// local timezone; the Z suffix reminds).
pub fn iso(ts: f64) -> String {
    let secs = ts as i64;
    let days = secs.div_euclid(86_400);
    let t = secs.rem_euclid(86_400) as u64;
    let (y, m, d) = civil(days);
    format!(
        "{y:04}-{m:02}-{d:02} {:02}:{:02}:{:02}Z",
        t / 3600,
        (t % 3600) / 60,
        t % 60
    )
}

fn str_args(name: &str, args: &[RtValue]) -> Result<Vec<String>, String> {
    match args.get(1) {
        None => Ok(Vec::new()),
        Some(RtValue::List(l)) => l
            .lock()
            .unwrap()
            .iter()
            .map(|v| match v {
                RtValue::Str(s) => Ok(s.clone()),
                other => Err(format!("{name} : arg {}", other.type_name())),
            })
            .collect(),
        Some(v) => Err(crate::terr!("{name} expects list, not {}", "{name} attend list, pas {}", v.type_name())),
    }
}

pub fn call_sys(name: &str, args: &[RtValue]) -> Result<RtValue, String> {
    match name {
        // `run_cmd("git", ["status"])` → {out,err,code}; no shell.
        "run_cmd" => match args.first() {
            Some(RtValue::Str(exe)) => spawn(exe, &str_args(name, args)?),
            Some(v) => Err(crate::terr!("run_cmd expects str, not {}", "run_cmd attend str, pas {}", v.type_name())),
            None => Err(crate::terr!("run_cmd expects 1-2 args", "run_cmd attend 1-2 args")),
        },
        // `exit()` / `exit(code)` / `exit(msg)` — `sys.exit` Python.
        "exit" => {
            let code = match args {
                [] | [RtValue::None] => 0,
                [RtValue::Int(i)] => *i as i32,
                [v] => {
                    eprintln!("{v}");
                    1
                }
                _ => 2,
            };
            std::process::exit(code)
        }
        // `sh("git status")` — through the OS shell.
        "sh" => match args {
            [RtValue::Str(c)] => {
                if cfg!(windows) {
                    spawn("cmd", &["/C".into(), c.clone()])
                } else {
                    spawn("sh", &["-c".into(), c.clone()])
                }
            }
            [v] => Err(crate::terr!("sh expects str, not {}", "sh attend str, pas {}", v.type_name())),
            _ => Err(crate::terr!("sh expects 1 arg, got {}", "sh attend 1 arg, reçu {}", args.len())),
        },
        "date" => Ok(RtValue::Str(iso(crate::iofns::now_secs()))),
        "fmt_time" => match args {
            [RtValue::Float(t)] => Ok(RtValue::Str(iso(*t))),
            [RtValue::Int(t)] => Ok(RtValue::Str(iso(*t as f64))),
            [v] => Err(crate::terr!("fmt_time expects num, not {}", "fmt_time attend num, pas {}", v.type_name())),
            _ => Err(crate::terr!("fmt_time expects 1 arg, got {}", "fmt_time attend 1 arg, reçu {}", args.len())),
        },
        "read_stdin" => {
            let mut s = String::new();
            std::io::stdin()
                .read_to_string(&mut s)
                .map_err(|e| format!("read_stdin: {e}"))?;
            Ok(RtValue::Str(s))
        }
        _ => Err(crate::terr!("unknown sys: {name}", "sys inconnu: {name}")),
    }
}
