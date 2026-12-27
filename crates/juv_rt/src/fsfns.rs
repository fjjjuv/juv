//! fs/path builtins (DX.1) — everyday file tasks
//! in one call: `basename`, `dirname`, `extname`, `join_path`,
//! `mkdir`, `rm`, `cp`, `mv`, `ls` (simple `*` glob).

use crate::RtValue;
use std::path::{Path, PathBuf};

pub const FS_FNS: &[&str] = &[
    "basename", "dirname", "extname", "join_path", "cwd",
    "mkdir", "rm", "cp", "mv", "ls", "is_dir", "walk",
];

fn p1(name: &str, args: &[RtValue]) -> Result<String, String> {
    match args {
        [RtValue::Str(p)] => Ok(p.clone()),
        [v] => Err(crate::terr!("{name} expects str, not {}", "{name} attend str, pas {}", v.type_name())),
        _ => Err(crate::terr!("{name} expects 1 arg, got {}", "{name} attend 1 arg, reçu {}", args.len())),
    }
}

fn p2(name: &str, args: &[RtValue]) -> Result<(String, String), String> {
    match args {
        [RtValue::Str(a), RtValue::Str(b)] => Ok((a.clone(), b.clone())),
        [_, _] => Err(crate::terr!("{name} expects (str, str)", "{name} attend (str, str)")),
        _ => Err(crate::terr!("{name} expects 2 args, got {}", "{name} attend 2 args, reçu {}", args.len())),
    }
}

/// Path component, "" if absent.
fn comp(p: &str, f: impl Fn(&Path) -> Option<&std::ffi::OsStr>) -> String {
    f(Path::new(p)).map(|s| s.to_string_lossy().into_owned()).unwrap_or_default()
}

/// `*` = any sequence (home-grown glob, no dependency).
pub(crate) fn star(pat: &str, s: &str) -> bool {
    let (p, b) = (pat.as_bytes(), s.as_bytes());
    let (mut i, mut j, mut m, mut st) = (0usize, 0usize, 0usize, usize::MAX);
    while j < b.len() {
        if i < p.len() && (p[i] == b'?' || p[i] == b[j]) {
            i += 1;
            j += 1;
        } else if i < p.len() && p[i] == b'*' {
            st = i;
            m = j;
            i += 1;
        } else if st != usize::MAX {
            i = st + 1;
            m += 1;
            j = m;
        } else {
            return false;
        }
    }
    while i < p.len() && p[i] == b'*' {
        i += 1;
    }
    i == p.len()
}

/// `ls("dir")` → entries; `ls("dir/*.juv")` → filtered by pattern.
fn ls(pat: &str) -> Result<Vec<RtValue>, String> {
    let (dir, filt) = match pat.rsplit_once(['/', '\\']) {
        Some((d, f)) => (if d.is_empty() { "." } else { d }, f),
        None => (pat, "*"),
    };
    let rd = std::fs::read_dir(dir).map_err(|e| format!("ls({pat}): {e}"))?;
    let mut out = Vec::new();
    for e in rd {
        let e = e.map_err(|e| format!("ls({pat}): {e}"))?;
        let n = e.file_name().to_string_lossy().into_owned();
        if star(filt, &n) {
            out.push(RtValue::Str(if filt == "*" && !pat.contains(['*', '?']) {
                PathBuf::from(dir).join(&n).to_string_lossy().into_owned()
            } else {
                n
            }));
        }
    }
    Ok(out)
}

pub fn call_fs(name: &str, args: &[RtValue]) -> Result<RtValue, String> {
    match name {
        "basename" => Ok(RtValue::Str(comp(&p1(name, args)?, |p| p.file_name()))),
        "dirname" => {
            let p = p1(name, args)?;
            Ok(RtValue::Str(Path::new(&p).parent().map(|d| d.to_string_lossy().into_owned()).unwrap_or_default()))
        }
        "extname" => Ok(RtValue::Str(comp(&p1(name, args)?, |p| p.extension()))),
        "join_path" => {
            let mut pb = PathBuf::new();
            for a in args {
                let RtValue::Str(s) = a else {
                    return Err(crate::terr!("join_path expects str, not {}", "join_path attend str, pas {}", a.type_name()));
                };
                pb.push(s);
            }
            Ok(RtValue::Str(pb.to_string_lossy().into_owned()))
        }
        "mkdir" => {
            let p = p1(name, args)?;
            std::fs::create_dir_all(&p).map(|_| RtValue::None).map_err(|e| format!("mkdir({p}): {e}"))
        }
        "rm" => {
            let p = p1(name, args)?;
            let m = Path::new(&p);
            let r = if m.is_dir() { std::fs::remove_dir_all(m) } else { std::fs::remove_file(m) };
            r.map(|_| RtValue::None).map_err(|e| format!("rm({p}): {e}"))
        }
        "cp" => {
            let (a, b) = p2(name, args)?;
            std::fs::copy(&a, &b).map(|_| RtValue::None).map_err(|e| format!("cp({a},{b}): {e}"))
        }
        "mv" => {
            let (a, b) = p2(name, args)?;
            let r = std::fs::rename(&a, &b).or_else(|_| {
                std::fs::copy(&a, &b).and_then(|_| {
                    if Path::new(&a).is_dir() { std::fs::remove_dir_all(&a) } else { std::fs::remove_file(&a) }
                })
            });
            r.map(|_| RtValue::None).map_err(|e| format!("mv({a},{b}): {e}"))
        }
        "ls" => Ok(RtValue::list(ls(&p1(name, args)?)?)),
        "walk" => {
            let (dir, pat) = match args {
                [RtValue::Str(d)] => (d.clone(), String::from("*")),
                [RtValue::Str(d), RtValue::Str(p)] => (d.clone(), p.clone()),
                [_, _] => return Err(crate::terr!("walk expects (str, str)", "walk attend (str, str)")),
                [v] => return Err(crate::terr!("walk expects str, not {}", "walk attend str, pas {}", v.type_name())),
                _ => return Err(crate::terr!("walk expects 1..2 args, got {}", "walk attend 1..2 args, reçu {}", args.len())),
            };
            Ok(RtValue::list(crate::fswalk::walk(&dir, &pat)?))
        }
        "is_dir" => Ok(RtValue::Bool(Path::new(&p1(name, args)?).is_dir())),
        // `cwd()` — répertoire courant (`os.getcwd` Python).
        "cwd" => match args {
            [] => std::env::current_dir()
                .map(|p| RtValue::Str(p.to_string_lossy().into_owned()))
                .map_err(|e| crate::terr!("cwd: {e}", "cwd : {e}")),
            _ => Err(crate::terr!("cwd expects 0 args", "cwd sans argument")),
        },
        _ => Err(crate::terr!("unknown fs: {name}", "fs inconnu: {name}")),
    }
}
