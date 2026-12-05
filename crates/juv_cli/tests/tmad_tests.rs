//! TMAD e2e : Juv écrit un buffer → les lecteurs de référence
//! Python (tmad.py) et C (tmad.h) le relisent. Sauté si les
//! outils sont absents.

use std::process::Command;

fn juv() -> &'static str {
    env!("CARGO_BIN_EXE_juv")
}

fn have(cmd: &str) -> bool {
    Command::new(cmd)
        .arg("--version")
        .output()
        .map(|o| o.status.success())
        .unwrap_or(false)
}

fn python() -> &'static str {
    if have("python") { "python" } else { "py" }
}

fn dir(tag: &str) -> std::path::PathBuf {
    let d = std::env::temp_dir()
        .join(format!("juv_tmadc_{}_{}", std::process::id(), tag));
    std::fs::create_dir_all(&d).unwrap();
    d
}

/// Racine du workspace (crates/juv_cli → ../..). Pas de canonicalize :
/// le préfixe \\?\ Windows n'est pas compris par gcc/python.
fn root() -> std::path::PathBuf {
    std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// Juv écrit + relit un buffer ; Python le lit à son tour.
#[test]
fn juv_writes_python_reads() {
    if !have("python") && !have("py") {
        return;
    }
    let d = dir("py");
    std::fs::write(
        d.join("w.juv"),
        "buf_write(\"v.tmad\", [10, 20, 30])\nprint(buf_info(\"v.tmad\"))\nprint(buf_read(\"v.tmad\"))\n",
    )
    .unwrap();
    let o = Command::new(juv())
        .args(["run", "w.juv"])
        .current_dir(&d)
        .output()
        .unwrap();
    assert!(o.status.success());
    let out = String::from_utf8_lossy(&o.stdout);
    assert!(out.contains("TMAD1 i64[3]"), "stdout: {out}");
    assert!(out.contains("[10, 20, 30]"), "stdout: {out}");
    // Lecteur Python de référence sur le fichier produit par Juv.
    let o = Command::new(python())
        .arg(root().join("docs/tmad/tmad.py"))
        .arg(d.join("v.tmad"))
        .output()
        .unwrap();
    assert!(o.status.success());
    let out = String::from_utf8_lossy(&o.stdout);
    assert!(out.contains("i64[3]") && out.contains("[10, 20, 30]"), "python: {out}");
    std::fs::remove_dir_all(&d).ok();
}

/// Juv écrit ; un programme C utilisant tmad.h lit et somme.
#[test]
fn juv_writes_c_reads() {
    let cc = ["cc", "gcc", "clang"]
        .iter()
        .find(|c| have(c))
        .map(|s| *s);
    let Some(cc) = cc else { return };
    let d = dir("c");
    std::fs::write(
        d.join("w.juv"),
        "buf_write(\"v.tmad\", [5, 6, 7])\n",
    )
    .unwrap();
    let o = Command::new(juv())
        .args(["run", "w.juv"])
        .current_dir(&d)
        .output()
        .unwrap();
    assert!(o.status.success());
    std::fs::write(
        d.join("r.c"),
        "#include \"tmad.h\"\n#include <stdio.h>\nint main(void) {\n    tmad_buf b;\n    int rc = tmad_read(\"v.tmad\", &b);\n    if (rc) { printf(\"rc=%d\\n\", rc); return 1; }\n    long long s = 0;\n    for (uint64_t i = 0; i < b.count; i++) s += b.i64[i];\n    printf(\"i64[%llu] sum=%lld\\n\", (unsigned long long)b.count, s);\n    tmad_free(&b);\n    return 0;\n}\n",
    )
    .unwrap();
    let o = Command::new(cc)
        .args(["r.c", "-o", "r", "-I"])
        .arg(root().join("docs/tmad"))
        .current_dir(&d)
        .output()
        .unwrap();
    assert!(o.status.success(), "cc: {}", String::from_utf8_lossy(&o.stderr));
    let o = Command::new(d.join("r")).current_dir(&d).output().unwrap();
    let out = String::from_utf8_lossy(&o.stdout);
    assert!(out.contains("i64[3] sum=18"), "c: {out}");
    std::fs::remove_dir_all(&d).ok();
}
