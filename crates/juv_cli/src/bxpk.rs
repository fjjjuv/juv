//! Real `.xapk` — `{manifest.json, *.apk}` ZIP container recognized by
//! XAPK installers (APKPure, APKM Installer…). Reuses `zipw`.

use crate::{bman, zipw};
use std::path::Path;

/// XAPK v2 manifest.json — metadata expected by installers.
/// `version_code` = major part of `version` ("1.2" → 1).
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

/// Produces `jb/<Name>.xapk` from the already-signed `.apk`.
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
