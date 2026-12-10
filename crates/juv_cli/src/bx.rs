//! Cross-compilation desktop (M9) — `x86_64-unknown-linux-musl` est
//! **self-contained** dans rustup : std musl + crt + `rust-lld`
//! livrés → vrai binaire ELF Linux sans AUCUN toolchain externe.
//! Le payload `JUVAPP1` s'y append comme sous Windows → exécutable
//! Linux auto-extractible réel produit depuis Windows.
//!
//! Recette vérifiée : linker = rust-lld.exe (flavor ld.lld) ;
//! `libdl/libm/libpthread/librt.a` = archives VIDES `!<arch>\n`
//! (musl : tout est dans libc.a — self-contained ne les livre pas).

use std::path::{Path, PathBuf};
use std::process::Command;

/// Triples ciblables sans sysroot externe (musl = auto-suffisant).
const SELF_CONTAINED: &[(&str, &str)] = &[
    ("linux-x86_64", "x86_64-unknown-linux-musl"),
    ("linux-aarch64", "aarch64-unknown-linux-musl"),
];

fn cargo() -> String {
    std::env::var("USERPROFILE")
        .map(|u| format!("{u}/.cargo/bin/cargo.exe"))
        .unwrap_or_else(|_| "cargo".into())
}

/// `rustc --print sysroot` → `<sysroot>/lib/rustlib/<host>/bin/rust-lld`.
fn rust_lld() -> Option<PathBuf> {
    let rustc = std::env::var("USERPROFILE")
        .map(|u| format!("{u}/.cargo/bin/rustc.exe"))
        .unwrap_or_else(|_| "rustc".into());
    let out = Command::new(rustc)
        .arg("--print")
        .arg("sysroot")
        .output()
        .ok()?;
    let sys = String::from_utf8_lossy(&out.stdout).trim().to_string();
    let rl = Path::new(&sys).join("lib/rustlib");
    let rd = std::fs::read_dir(rl).ok()?;
    for host in rd.flatten() {
        for n in ["rust-lld.exe", "rust-lld"] {
            let p = host.path().join("bin").join(n);
            if p.exists() {
                return Some(p);
            }
        }
    }
    None
}

/// `~/.juvsdk/compat/` : archives vides pour les libs absentes du
/// self-contained musl (`-ldl` demandé par std ; dlopen = dans libc).
fn compat_dir() -> Result<PathBuf, String> {
    let d = crate::jsdk::sdk_dir().join("compat");
    let _ = std::fs::create_dir_all(&d);
    for lib in ["libdl.a", "libm.a", "libpthread.a", "librt.a", "libutil.a"] {
        let p = d.join(lib);
        if !p.exists() {
            std::fs::write(&p, b"!<arch>\n").map_err(|e| format!("{lib} : {e}"))?;
        }
    }
    Ok(d)
}

/// Compile `juv` (bin) pour `triple` puis append le payload.
fn cross_bin(triple: &str, name: &str, files: &[(String, Vec<u8>)], jb: &Path) -> Result<PathBuf, String> {
    let lld = rust_lld().ok_or("rust-lld introuvable (rustup)")?;
    crate::jsdkj::rust_target_add(triple)?;
    let compat = compat_dir()?;
    let ws = crate::bapk2::workspace()?;
    let rustflags = format!(
        "-C linker={} -C linker-flavor=ld.lld -L {}",
        lld.display(),
        compat.display()
    );
    let st = Command::new(cargo())
        .args(["build", "--release", "--target", triple, "--bin", "juv"])
        .env("RUSTFLAGS", rustflags)
        .current_dir(&ws)
        .status()
        .map_err(|e| format!("cargo : {e}"))?;
    if !st.success() {
        return Err(format!("cargo --target {triple} a échoué (cible rustup installée ?)"));
    }
    let elf = ws.join(format!("target/{triple}/release/juv"));
    if !elf.exists() {
        return Err(format!("{} introuvable", elf.display()));
    }
    let out = jb.join(format!("{name}-{triple}"));
    crate::pkg::write_payload(&elf, &out, files).map_err(|e| e.to_string())?;
    Ok(out)
}

/// `juv build linux` depuis n'importe quel OS : tente les cibles musl
/// self-contained → vrai ELF ; sinon abstention nommée.
pub fn try_linux(m: &crate::bman::Manifest, files: &[(String, Vec<u8>)], jb: &Path) -> i32 {
    for (tag, triple) in SELF_CONTAINED {
        eprintln!("  [cross] {tag} → cargo --target {triple} …");
        match cross_bin(triple, &m.name.replace(' ', "_"), files, jb) {
            Ok(out) => {
                eprintln!("  [ok] {} — binaire Linux réel (ELF musl statique)", out.display());
            }
            Err(e) => {
                eprintln!("  [abstention] {tag} : {e}");
            }
        }
    }
    0
}
