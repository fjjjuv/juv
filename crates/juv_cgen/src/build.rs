//! Compilation C → bibliothèque partagée via le compilateur système.
//!
//! Cherche `cc`, puis `gcc`, puis `clang` sur le PATH — aucun crate.
//! Écrit `<lib>.c` à côté de la bibliothèque (gardé pour le debug).

use std::path::{Path, PathBuf};
use std::process::Command;

/// Compile `c_src` en `.dll`/`.so` à `lib_path`. Erreur propre sinon.
pub fn build_lib(c_src: &str, lib_path: &Path) -> Result<(), String> {
    let cc = find_cc()
        .ok_or_else(|| "aucun compilateur C (cc/gcc/clang) sur le PATH".to_string())?;
    let src_path = lib_path.with_extension("c");
    std::fs::write(&src_path, c_src).map_err(|e| e.to_string())?;
    // -O3 -march=native : vectorise les boucles n_* sur la machine
    // locale (la dll est un cache — jamais distribuée). Repli -O2
    // si le compilateur ne connaît pas `-march=native`.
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

/// Chemin de la bibliothèque pour un `.juv` donné (à côté du source).
pub fn lib_path_for(juv: &Path) -> PathBuf {
    let ext = if cfg!(windows) { "cg.dll" } else { "cg.so" };
    juv.with_extension(ext)
}
