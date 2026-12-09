//! `.xapk` réel — conteneur ZIP `{manifest.json, *.apk}` reconnu par
//! les installeurs XAPK (APKPure, APKM Installer…). Réutilise `zipw`.

use crate::{bman, zipw};
use std::path::Path;

/// manifest.json XAPK v2 — métadonnées attendues par les installeurs.
/// `version_code` = partie majeure de `version` ("1.2" → 1).
fn xapk_manifest(m: &bman::Manifest, apk_file: &str, size: u64) -> String {
    let vcode: u64 = m
        .version
        .split('.')
        .next()
        .and_then(|s| s.trim().parse().ok())
        .unwrap_or(1);
    format!(
        "{{\"xapk_version\":2,\"name\":\"{}\",\"package_name\":\"{}\",\
         \"version_name\":\"{}\",\"version_code\":{},\
         \"split_apks\":[{{\"file\":\"{}\",\"id\":\"base\"}}],\
         \"total_size\":{},\"icon\":\"icon.png\",\"expansions\":[]}}",
        m.name,
        m.id,
        m.version,
        vcode,
        apk_file,
        size
    )
}

/// Produit `jb/<Name>.xapk` à partir du `.apk` déjà signé.
pub fn xapk(m: &bman::Manifest, apk: &Path, jb: &Path) -> Result<String, String> {
    let data = std::fs::read(apk).map_err(|e| format!("{}: {e}", apk.display()))?;
    let apk_name = apk
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_else(|| format!("{}.apk", m.id));
    let manifest = xapk_manifest(m, &apk_name, data.len() as u64);
    let ents = vec![
        zipw::Entry::new("manifest.json", manifest.into_bytes()),
        zipw::Entry::new(apk_name, data),
    ];
    let out = jb.join(format!("{}.xapk", m.name.replace(' ', "_")));
    std::fs::write(&out, zipw::build(&ents, 0)).map_err(|e| e.to_string())?;
    Ok(out.display().to_string())
}
