//! C compilation → shared library via the system compiler.
//!
//! Looks for `cc`, then `gcc`, then `clang` on PATH — no crates.
//! Writes `<lib>.c` next to the library (kept for debugging).

use std::path::{Path, PathBuf};
use std::process::Command;

/// Compiles `c_src` into `.dll`/`.so` at `lib_path`. Clean error otherwise.
pub fn build_lib(c_src: &str, lib_path: &Path) -> Result<(), String> {
    let cc = find_cc()
        .ok_or_else(|| juv_rt::terr!("no C compiler (cc/gcc/clang) on PATH", "aucun compilateur C (cc/gcc/clang) sur le PATH"))?;
    let src_path = lib_path.with_extension("c");
    std::fs::write(&src_path, c_src).map_err(|e| e.to_string())?;
    // -O3 -march=native: vectorizes the n_* loops on the local
    // machine (the dll is a cache — never distributed). Falls back
    // to -O2 if the compiler doesn't know `-march=native`.
    for flags in [["-O3", "-march=native"], ["-O2", ""]] {
        let mut cmd = Command::new(&cc);
        cmd.arg(flags[0]).arg("-shared");
        if !flags[1].is_empty() {
            cmd.arg(flags[1]);
        }
        if cfg!(unix) {
            cmd.arg("-fPIC");
        }
        cmd.arg("-o").arg(lib_path).arg(&src_path);
        let out = cmd.output().map_err(|e| e.to_string())?;
        if out.status.success() {
            return Ok(());
        }
        if flags[0] == "-O2" {
            return Err(format!(
                "{}: {}",
                cc,
                String::from_utf8_lossy(&out.stderr)
            ));
        }
    }
    Ok(())
}

fn find_cc() -> Option<String> {
    for cc in ["cc", "gcc", "clang"] {
        if Command::new(cc)
            .arg("--version")
            .output()
            .map(|o| o.status.success())
            .unwrap_or(false)
        {
            return Some(cc.into());
        }
    }
    None
}

/// Library path for a given `.juv` (next to the source).
pub fn lib_path_for(juv: &Path) -> PathBuf {
    let ext = if cfg!(windows) { "cg.dll" } else { "cg.so" };
    juv.with_extension(ext)
}
