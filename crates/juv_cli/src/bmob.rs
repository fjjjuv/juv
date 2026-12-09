//! Cibles mobiles de `juv build` (M9.2-M9.4) — android/ios :
//! squelettes de projet + manifestes générés, abstention nommée
//! quand le SDK manque (la génération elle-même ne plante jamais).

use crate::{bgen, bjni, bkt, bman, bscan};
use std::path::Path;

pub fn write_gen(path: &Path, s: &str) {
    if let Some(p) = path.parent() {
        let _ = std::fs::create_dir_all(p);
    }
    match std::fs::write(path, s) {
        Ok(()) => eprintln!("  [généré] {}", path.display()),
        Err(e) => eprintln!("  [erreur] {}: {e}", path.display()),
    }
}

/// Emballe les sources `.juv` (chemins relatifs à `dir`).
pub fn bundle(dir: &Path, scan: &bscan::Scan) -> Vec<(String, Vec<u8>)> {
    let mut files = Vec::new();
    for p in &scan.juv {
        if let (Ok(d), Ok(rel)) = (std::fs::read(p), p.strip_prefix(dir)) {
            files.push((rel.to_string_lossy().replace('\\', "/"), d));
        }
    }
    files
}

fn seed(dir: &Path, files: &[(String, Vec<u8>)]) {
    for (rel, data) in files {
        let dst = dir.join(rel);
        if let Some(p) = dst.parent() {
            let _ = std::fs::create_dir_all(p);
        }
        let _ = std::fs::write(&dst, data);
    }
}

/// `.juvbuild/android/` : projet gradle + manifest + assets .juv.
pub fn android(m: &bman::Manifest, dir: &Path, jb: &Path) -> i32 {
    let scan = bscan::scan(dir);
    write_gen(&jb.join("app/src/main/AndroidManifest.xml"), &bgen::android_manifest(m));
    write_gen(&jb.join("settings.gradle"), "rootProject.name = 'juv-app'\ninclude ':app'\n");
    write_gen(
        &jb.join("app/build.gradle"),
        "// généré par juv — runtime : `cargo build -p juv_ffi --target\n\
         // aarch64-linux-android --release` puis copier libjuv.so dans\n\
         // app/src/main/jniLibs/arm64-v8a/ avant `gradle assembleRelease`\n",
    );
    // Lanceur Java : permissions runtime + cycle de vie + USB OTG,
    // + pont JNI fixe `com.juv.runtime.JuvBridge` → libjuv.so.
    let pkg_dir = m.id.replace('.', "/");
    write_gen(
        &jb.join(format!("app/src/main/java/{pkg_dir}/JuvActivity.java")),
        &bkt::juv_activity(m),
    );
    write_gen(
        &jb.join("app/src/main/java/com/juv/runtime/JuvBridge.java"),
        &bjni::juv_bridge(),
    );
    let files = bundle(dir, &scan);
    seed(&jb.join("app/src/main/assets"), &files);
    eprintln!("  [généré] {}/app/src/main/assets/ ({} sources)", jb.display(), files.len());
    // Pipeline réel : SDK auto-installé dans ~/.juvsdk si absent —
    // javac→d8→aapt→zipalign→apksigner + libjuv.so (cargo+NDK).
    match crate::bapk::real_apk(m, jb) {
        Ok(apk) => {
            eprintln!("  [apk] {} — installable (signature debug)", apk);
            // .xapk = zip réel {manifest.json, apk} — trivial via zipw.
            match crate::bxpk::xapk(m, Path::new(&apk), jb) {
                Ok(x) => eprintln!("  [xapk] {x}"),
                Err(e) => eprintln!("  [avertissement] xapk : {e}"),
            }
        }
        Err(e) => {
            eprintln!(
                "  [abstention] .apk non produit : {e}\n  \
                 projet gradle complet conservé dans {} (gradle assembleRelease)",
                jb.display()
            );
        }
    }
    0
}

/// `.juvbuild/ios/` : squelette `.app` + Info.plist + payload +
/// `.ipa` NON SIGNÉ (conteneur Payload/ réel — à signer via un Mac,
/// CI, ou service de signature ; Mach-O arm64 exige le SDK Apple,
/// non redistribuable — abstention nommée pour cette seule étape).
pub fn ios(m: &bman::Manifest, dir: &Path, jb: &Path) -> i32 {
    let scan = bscan::scan(dir);
    let appdir = jb.join(format!("{}.app", m.name.replace(' ', "_")));
    write_gen(&appdir.join("Info.plist"), &bgen::info_plist(m));
    write_gen(&appdir.join("AppDelegate.swift"), &bjni::app_delegate(m));
    write_gen(&appdir.join("juvapp.h"), &bjni::juvapp_h());
    let files = bundle(dir, &scan);
    seed(&appdir.join("Payload"), &files);
    // .ipa = ZIP contenant Payload/<App>.app/** — produit réel,
    // signature déléguée (SDK Apple non redistribuable).
    let mut ents = Vec::new();
    let app = m.name.replace(' ', "_");
    for rel in ["Info.plist", "AppDelegate.swift", "juvapp.h"] {
        if let Ok(d) = std::fs::read(appdir.join(rel)) {
            ents.push(crate::zipw::Entry::new(format!("Payload/{app}.app/{rel}"), d));
        }
    }
    for (rel, data) in &files {
        ents.push(crate::zipw::Entry::new(format!("Payload/{app}.app/{rel}"), data.clone()));
    }
    let ipa = jb.join(format!("{app}.ipa"));
    match std::fs::write(&ipa, crate::zipw::build(&ents, 0)) {
        Ok(()) => eprintln!("  [ipa] {} (non signé)", ipa.display()),
        Err(e) => eprintln!("  [erreur] ipa : {e}"),
    }
    // Signature : réelle sur macOS (xcrun clang + codesign ad-hoc) ;
    // ailleurs → workflow GitHub `macos-14` généré = la solution sans Mac.
    match crate::bipa::signed_ipa(m, &appdir, jb) {
        Ok(p) => eprintln!("  [ipa signé] {p}"),
        Err(e) => {
            eprintln!("  [abstention signature] {e}");
            let wf = crate::bipa::workflows_dir(dir).join("juv-ios.yml");
            write_gen(&wf, &crate::bipa::ios_workflow(dir));
            eprintln!("  → push ce workflow : l'artifact `ipa-signe` contient le .ipa");
        }
    }
    0
}
