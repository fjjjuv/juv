//! Tests du lanceur généré (`bkt::juv_activity`) — pont
//! `.juv_perms` N62 + alignement JUV_PERMS/JUV_PERM_NAMES.

#![cfg(test)]

use crate::bman::{Manifest, Perm};

fn man(perms: &[&str]) -> Manifest {
    Manifest {
        name: "T".into(),
        id: "com.juv.t".into(),
        main: "main.juv".into(),
        perms: perms
            .iter()
            .map(|n| Perm { name: n.to_string(), msg: None })
            .collect(),
        ..Default::default()
    }
}

/// N62 — le lanceur écrit les perms accordées dans `.juv_perms`
/// (has_permission/ask_permission lisent l'état réel, plus de
/// `false` fixe sur gated) + INTERNET/"reseau" toujours présents.
#[test]
fn activity_writes_juv_perms_bridge() {
    let j = crate::bkt::juv_activity(&man(&["camera", "gps"]));
    for needle in [
        ".juv_perms",
        "writePerms(dir)",
        "onRequestPermissionsResult",
        "checkSelfPermission",
        "JUV_PERM_NAMES",
        "\"camera\"",
        "\"gps\"",
        "\"reseau\"",
        "android.Manifest.permission.INTERNET",
        "android.Manifest.permission.CAMERA",
    ] {
        assert!(j.contains(needle), "missing `{needle}` in generated JuvActivity");
    }
}

/// `perms = ["reseau"]` → INTERNET une seule fois et les deux
/// tableaux restent ALIGNÉS (indice i ↔ même perm).
#[test]
fn perm_arrays_stay_aligned() {
    let j = crate::bkt::juv_activity(&man(&["reseau", "camera", "camera"]));
    assert_eq!(j.matches("android.Manifest.permission.INTERNET,").count(), 1);
    let perms = j.split("JUV_PERMS = {").nth(1).unwrap();
    let names = j.split("JUV_PERM_NAMES = {").nth(1).unwrap();
    let n_perms = perms[..perms.find("};").unwrap()].matches("permission.").count();
    let n_names = names[..names.find("};").unwrap()].matches('"').count() / 2;
    assert_eq!(n_perms, n_names, "JUV_PERMS/JUV_PERM_NAMES misaligned");
}
