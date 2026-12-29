//! Tests du scan AST `bperms::detected` (zero-config) — perms
//! littérales, wired, arg dynamique signalé.

#![cfg(test)]

use crate::bperms::detected;

fn src(body: &str) -> std::path::PathBuf {
    let d = std::env::temp_dir().join(format!("juvbp{}", std::process::id()));
    std::fs::create_dir_all(&d).unwrap();
    let p = d.join(format!("a{}.juv", body.len()));
    std::fs::write(&p, body).unwrap();
    p
}

/// `has_permission`/`ask_permission("x")` littéraux → perms
/// détectées ; `wired_open` → usb ; pas de faux dynamique.
#[test]
fn detects_perms_and_usb() {
    let p = src(
        "def go():\n  if has_permission(\"camera\"):\n    print(1)\n  else:\n    ask_permission(\"micro\")\n  wired_open(\"usb\")\n",
    );
    let f = detected(&[p.clone()]);
    assert!(f.perms.contains("camera") && f.perms.contains("micro") && f.usb);
    assert!(!f.dyn_perm);
    std::fs::remove_dir_all(p.parent().unwrap()).ok();
}

/// Arg non littéral → `dyn_perm` (le build prévient : déclarer
/// dans `perms:` pour être sûr). Perm dans un `try`/`match`
/// imbriqué → trouvée quand même (walk complet).
#[test]
fn dynamic_arg_flagged_and_nested_found() {
    let p = src(
        "def go(p):\n  ask_permission(p)\n  try:\n    match x:\n      case 1:\n        ask_permission(\"gps\")\n  except:\n    pass\n",
    );
    let f = detected(&[p]);
    assert!(f.dyn_perm && f.perms.contains("gps"));
}
