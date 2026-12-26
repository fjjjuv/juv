//! Desktop cross-compilation (M9) — `x86_64-unknown-linux-musl` is
//! **self-contained** in rustup: musl std + crt + `rust-lld`
//! shipped → a real Linux ELF binary with NO external toolchain.
//! The `JUVAPP1` payload appends to it like on Windows → a real
//! self-extracting Linux executable produced from Windows.
//!
//! Recette vérifiée : linker = rust-lld.exe (flavor ld.lld) ;
//! `libdl/libm/libpthread/librt.a` = archives VIDES `!<arch>\n`
//! (musl: everything is in libc.a — self-contained doesn't ship them).

use std::path::{Path, PathBuf};
use std::process::Command;

/// Triples targetable without an external sysroot (musl = self-sufficient).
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

/// `~/.juvsdk/compat/`: empty archives for libs missing from
/// self-contained musl (`-ldl` requested by std; dlopen = in libc).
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

/// Compiles `juv` (bin) for `triple` then appends the payload.
fn cross_bin(triple: &str, name: &str, files: &[(String, Vec<u8>)], jb: &Path) -> Result<PathBuf, String> {
    let lld = rust_lld().ok_or(juv_rt::terr!("rust-lld not found (rustup)", "rust-lld introuvable (rustup)"))?;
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
        return Err(juv_rt::terr!("{} not found", "{} introuvable", elf.display()));
    }
    let out = jb.join(format!("{name}-{triple}"));
    crate::pkg::write_payload(&elf, &out, files).map_err(|e| e.to_string())?;
    Ok(out)
}

/// `juv build linux` from any OS: tries self-contained musl
/// targets → real ELF; else named abstention.
pub fn try_linux(m: &crate::bman::Manifest, files: &[(String, Vec<u8>)], jb: &Path) -> i32 {
    let mut made = false;
    for (tag, triple) in SELF_CONTAINED {
        eprintln!("  [cross] {tag} → cargo --target {triple} …");
        match cross_bin(triple, &m.name.replace(' ', "_"), files, jb) {
            Ok(out) => {
                eprintln!("  [ok] {} — binaire Linux réel (ELF musl statique)", out.display());
                made = true;
            }
            Err(e) => {
                eprintln!("  [abstention] {tag} : {e}");
            }
        }
    }
    if made { 0 } else { 1 } // aucun ELF produit = échec
}
