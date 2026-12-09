//! `.ipa` SIGNÉ — possible partout où `codesign` existe : tout hôte
//! macOS (ou le runner GitHub `macos-*` généré par `ios_workflow`).
//! Pipeline : stub C `juvapp_main` → `xcrun clang` (+`libjuv.a`
//! aarch64-apple-ios) → exécutable Mach-O dans `.app` →
//! `codesign -fs -` (ad-hoc, installable TrollStore/jailbreak/AltStore
//! re-sign) → `zip -r` Payload. Hors macOS : abstention nommée +
//! workflow CI = la solution sans Mac.

use crate::{bman, bmob};
use std::path::{Path, PathBuf};
use std::process::Command;

fn run(cmd: &mut Command) -> Result<String, String> {
    let o = cmd
        .output()
        .map_err(|e| format!("{} introuvable : {e}", cmd.get_program().to_string_lossy()))?;
    if o.status.success() {
        Ok(String::from_utf8_lossy(&o.stdout).into_owned())
    } else {
        Err(format!(
            "{} → code {:?} : {}",
            cmd.get_program().to_string_lossy(),
            o.status.code(),
            String::from_utf8_lossy(&o.stderr)
        ))
    }
}

/// Stub C : point d'entrée de l'exécutable iOS → démarre la session Juv.
pub fn stub_main() -> &'static str {
    "// généré par juv — lanceur minimal ; un vrai lifecycle UI exige\n\
     // AppDelegate.swift généré (UIApplicationMain) — ce stub suffit\n\
     // pour un binaire signé exécutable/testable.\n\
     #include <stdlib.h>\n#include <string.h>\n\
     #include \"juvapp.h\"\n\
     int main(int argc, char **argv) {\n\
     \x20 char dir[4096];\n\
     \x20 const char *home = getenv(\"JUV_APP_DIR\");\n\
     \x20 if (!home) home = \".\";\n\
     \x20 snprintf(dir, sizeof dir, \"%s\", home);\n\
     \x20 return juv_app_start(dir, \"src/main.juv\");\n\
     }\n"
}

/// Compile le Mach-O + signe (ad-hoc) + zippe → `jb/<App>.ipa`.
/// `jb/libjuv.a` doit exister : `cargo build -p juv_ffi --release
/// --target aarch64-apple-ios`.
pub fn signed_ipa(m: &bman::Manifest, appdir: &Path, jb: &Path) -> Result<String, String> {
    if !cfg!(target_os = "macos") {
        return Err("hôte non-macOS — codesign/Xcode absents".into());
    }
    let libjuv = jb.join("libjuv.a");
    if !libjuv.exists() {
        return Err("libjuv.a absente : cargo build -p juv_ffi \
                    --release --target aarch64-apple-ios"
            .into());
    }
    let exe = m.name.replace(' ', "_");
    bmob::write_gen(&appdir.join("juvapp_main.c"), stub_main());
    // Mach-O arm64 via clang du SDK iPhone (xcrun trouve le sysroot).
    run(Command::new("xcrun").args([
        "-sdk", "iphoneos", "clang", "-arch", "arm64",
        "-miphoneos-version-min=13.0", "-O2",
        "-o",
    ]).arg(appdir.join(&exe)).arg(appdir.join("juvapp_main.c")).arg(&libjuv))?;
    // Signature ad-hoc (pas de certificat) — valide pour sideload ;
    // une vraie identité se branche ici : `codesign -fs <identité>`.
    run(Command::new("codesign").args(["-fs", "-"]).arg(appdir))?;
    // Emballage : Payload/<App>.app/ zippé (zip macOS = deflate ok).
    let payload = jb.join("Payload");
    let _ = std::fs::remove_dir_all(&payload);
    std::fs::create_dir_all(&payload).map_err(|e| e.to_string())?;
    let dst = payload.join(format!("{exe}.app"));
    copy_dir(appdir, &dst)?;
    let ipa = jb.join(format!("{exe}.ipa"));
    run(Command::new("zip").args(["-qr"]).arg(&ipa).arg("Payload").current_dir(jb))?;
    Ok(ipa.display().to_string())
}

fn copy_dir(src: &Path, dst: &Path) -> Result<(), String> {
    std::fs::create_dir_all(dst).map_err(|e| e.to_string())?;
    for e in std::fs::read_dir(src).map_err(|e| e.to_string())? {
        let e = e.map_err(|x| x.to_string())?;
        let (s, d) = (e.path(), dst.join(e.file_name()));
        if e.file_type().map_err(|x| x.to_string())?.is_dir() {
            copy_dir(&s, &d)?;
        } else {
            std::fs::copy(&s, &d).map_err(|e2| format!("{}: {e2}", s.display()))?;
        }
    }
    Ok(())
}

/// Workflow GitHub Actions : le runner `macos-14` a Xcode + codesign
/// → produit l'`.ipa` signé (ad-hoc) en artifact. Gratuit, légal,
/// sans posséder de Mac. Identité réelle possible via secrets.
pub fn ios_workflow(app_dir: &Path) -> String {
    let dir = app_dir.display().to_string().replace('\\', "/");
    let dir = if dir.is_empty() || dir == "." { "." } else { dir.as_str() };
    format!(
        "name: juv-ios\non: [workflow_dispatch]\njobs:\n  ipa:\n    runs-on: macos-14\n\
        \x20   steps:\n\
        \x20     - uses: actions/checkout@v4\n\
        \x20     - uses: dtolnay/rust-toolchain@stable\n        with:\n\
        \x20         targets: aarch64-apple-ios\n\
        \x20     - run: cargo build -p juv_ffi --release --target aarch64-apple-ios\n\
        \x20     - run: cargo build -p juv_cli\n\
        \x20     - run: mkdir -p {jb} && cp target/aarch64-apple-ios/release/libjuv.a {jb}/\n\
        \x20     - run: \"$GITHUB_WORKSPACE/target/debug/juv build ios\"\n        working-directory: {dir}\n\
        \x20     # Identité réelle optionnelle : importer le cert .p12 via secrets\n\
        \x20     # (APPLE_CERT/APPLE_PROV) puis `codesign -fs <identité>`.\n\
        \x20     - uses: actions/upload-artifact@v4\n        with:\n\
        \x20         name: ipa-signe\n          path: {ipapath}\n",
        jb = if dir == "." {
            ".juvbuild/ios".to_string()
        } else {
            format!("{dir}/.juvbuild/ios")
        },
        ipapath = if dir == "." {
            ".juvbuild/ios/*.ipa".to_string()
        } else {
            format!("{dir}/.juvbuild/ios/*.ipa")
        }
    )
}

/// Dossier cible du workflow dans le dépôt (racine = `.github/`).
pub fn workflows_dir(root: &Path) -> PathBuf {
    root.join(".github").join("workflows")
}
