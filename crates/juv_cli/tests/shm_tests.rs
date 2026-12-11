//! T1 shm — transferts bloc : `shm_put("t", off, [ints])` écrit
//! `[len|data…]` en cellules i64 brutes (memmove, zéro sérialisation)
//! et `shm_getlist` relit — intra-processus + inter-processus.

use std::process::Command;

fn juv() -> &'static str {
    env!("CARGO_BIN_EXE_juv")
}

fn dir(tag: &str) -> std::path::PathBuf {
    let d = std::env::temp_dir()
        .join(format!("juv_shm_{}_{}", std::process::id(), tag));
    std::fs::create_dir_all(&d).unwrap();
    d
}

/// Bloc écrit/relu dans le même processus + erreurs propres.
#[test]
fn block_put_get_same_proc() {
    let d = dir("same");
    std::fs::write(
        d.join("b.juv"),
        "shm_init(\"t_blk\", 64)\n\
         shm_put(\"t_blk\", 0, [11, 22, 33])\n\
         print(shm_get(\"t_blk\", 0))\n\
         print(shm_get(\"t_blk\", 2))\n\
         print(shm_getlist(\"t_blk\", 0))\n\
         shm_put(\"t_blk\", 10, [7, 8])\n\
         print(shm_getlist(\"t_blk\", 10))\n\
         try:\n    shm_put(\"t_blk\", 60, [1,2,3,4,5])\n\
         except e:\n    print(\"bor\", e)\n\
         try:\n    shm_put(\"t_blk\", 40, [1, \"s\"])\n\
         except e:\n    print(\"typ\", e)\n\
         print(shm_getlist(\"t_blk\", 30))\n\
         shm_put(\"t_blk\", 30, 999)\n\
         try:\n    shm_getlist(\"t_blk\", 30)\n\
         except e:\n    print(\"cor\", e)\n",
    )
    .unwrap();
    let o = Command::new(juv())
        .args(["run", "b.juv"])
        .current_dir(&d)
        .output()
        .unwrap();
    assert!(o.status.success());
    let out = String::from_utf8_lossy(&o.stdout);
    assert!(out.contains("3\n22"), "stdout: {out}");
    assert!(out.contains("[11, 22, 33]"), "stdout: {out}");
    assert!(out.contains("[7, 8]"), "stdout: {out}");
    assert!(out.contains("out of 64"), "stdout: {out}");
    assert!(out.contains("list<int>"), "stdout: {out}");
    assert!(out.contains("[]"), "stdout: {out}");
    assert!(out.contains("corrompu"), "stdout: {out}");
    std::fs::remove_dir_all(&d).ok();
}

/// Bloc écrit par un processus, relu par un autre — le segment
/// vit tant que le writer le tient (vrai zéro-copie inter-proc).
#[test]
fn block_cross_process() {
    let d = dir("xproc");
    std::fs::write(
        d.join("w.juv"),
        "shm_init(\"t_xp\", 32)\n\
         shm_put(\"t_xp\", 0, [100, 200])\n\
         sleep(2500)\n",
    )
    .unwrap();
    std::fs::write(
        d.join("r.juv"),
        "print(shm_getlist(\"t_xp\", 0))\nprint(shm_get(\"t_xp\", 2))\n",
    )
    .unwrap();
    let mut w = Command::new(juv())
        .args(["run", "w.juv"])
        .current_dir(&d)
        .spawn()
        .unwrap();
    std::thread::sleep(std::time::Duration::from_millis(700));
    let o = Command::new(juv())
        .args(["run", "r.juv"])
        .current_dir(&d)
        .output()
        .unwrap();
    let out = String::from_utf8_lossy(&o.stdout);
    w.wait().ok();
    assert!(o.status.success(), "reader: {out}");
    assert!(out.contains("[100, 200]"), "stdout: {out}");
    assert!(out.contains("200"), "stdout: {out}");
    std::fs::remove_dir_all(&d).ok();
}

/// Compteur de références (header @16) : créateur = 1, chaque
/// attachement +1, `shm_close` −1 — observé entre processus.
#[test]
fn refcount_cross_process() {
    let d = dir("rc");
    std::fs::write(
        d.join("w.juv"),
        "shm_init(\"t_rc\", 32)\n\
         shm_put(\"t_rc\", 0, [5])\n\
         print(shm_refs(\"t_rc\"))\n\
         sleep(2500)\n\
         print(shm_refs(\"t_rc\"))\n\
         print(shm_close(\"t_rc\"))\n",
    )
    .unwrap();
    std::fs::write(
        d.join("r.juv"),
        "print(shm_getlist(\"t_rc\", 0))\n\
         print(shm_refs(\"t_rc\"))\n\
         print(shm_close(\"t_rc\"))\n",
    )
    .unwrap();
    let mut w = Command::new(juv())
        .args(["run", "w.juv"])
        .current_dir(&d)
        .spawn()
        .unwrap();
    std::thread::sleep(std::time::Duration::from_millis(700));
    let o = Command::new(juv())
        .args(["run", "r.juv"])
        .current_dir(&d)
        .output()
        .unwrap();
    let out = String::from_utf8_lossy(&o.stdout);
    w.wait().ok();
    // reader : attaché → refs 2 ; son close laisse 1 (writer).
    assert!(out.contains("[5]\n2\n1"), "stdout: {out}");
    std::fs::remove_dir_all(&d).ok();
}

/// `shm_free` : libération forcée — attachement local retiré,
/// un `shm_*` ultérieur échoue « segment absent ».
#[test]
fn free_same_proc() {
    let d = dir("free");
    std::fs::write(
        d.join("f.juv"),
        "shm_init(\"t_fr\", 32)\n\
         print(shm_refs(\"t_fr\"))\n\
         print(shm_free(\"t_fr\"))\n\
         try:\n    shm_get(\"t_fr\", 0)\n\
         except e:\n    print(\"abs\", e)\n",
    )
    .unwrap();
    let o = Command::new(juv())
        .args(["run", "f.juv"])
        .current_dir(&d)
        .output()
        .unwrap();
    let out = String::from_utf8_lossy(&o.stdout);
    assert!(o.status.success(), "out: {out}");
    assert!(out.contains("1\ntrue\nabs"), "stdout: {out}");
    std::fs::remove_dir_all(&d).ok();
}

/// Layout typé Arrow/TMAD `['TM'|dtype|ndim|dims|data]` :
/// int / f64 (promotion), n-dim, scalaire, erreurs propres.
#[test]
fn typed_block() {
    let d = dir("typed");
    std::fs::write(
        d.join("t.juv"),
        [
            "shm_init(\"t_ty\", 64)",
            "shm_put_t(\"t_ty\", 0, [[1, 2], [3, 4]])",
            "shm_put_t(\"t_ty\", 10, [[1.5, 2], [3, 4.25]])",
            "print(shm_get_t(\"t_ty\", 0))",
            "print(shm_get_t(\"t_ty\", 10))",
            "shm_put_t(\"t_ty\", 40, 7)",
            "print(shm_get_t(\"t_ty\", 40))",
            "try:",
            "    shm_put_t(\"t_ty\", 50, [[1], [2, 3]])",
            "except e:",
            "    print(\"rag\")",
            "shm_put(\"t_ty\", 55, [9, 9])",
            "try:",
            "    shm_get_t(\"t_ty\", 55)",
            "except e:",
            "    print(\"tm\")",
            "shm_free(\"t_ty\")",
        ]
        .join("
"),
    )
    .unwrap();
    let o = Command::new(juv())
        .args(["run", "t.juv"])
        .current_dir(&d)
        .output()
        .unwrap();
    let out = String::from_utf8_lossy(&o.stdout);
    assert!(o.status.success(), "out: {out}");
    assert!(out.contains("[[1, 2], [3, 4]]"), "stdout: {out}");
    assert!(out.contains("[[1.5, 2.0], [3.0, 4.25]]"), "stdout: {out}");
    assert!(out.contains("7"), "stdout: {out}");
    assert!(out.contains("rag"), "stdout: {out}");
    assert!(out.contains("tm"), "stdout: {out}");
    std::fs::remove_dir_all(&d).ok();
}

/// `shm_sweep` : un processus attaché SANS `shm_close` (tué)
/// laisse refs>0 — le sweep détecte le pid mort (registre @24)
/// et réclame l'attachement fantôme.
#[test]
fn sweep_dead_pid() {
    let d = dir("sweep");
    // Attacheur éphémère : attach (refs+1, slot pid) puis sort.
    std::fs::write(
        d.join("a.juv"),
        ["print(shm_get(\"t_sw\", 0))"].join("
"),
    )
    .unwrap();
    std::fs::write(
        d.join("w.juv"),
        [
            "shm_init(\"t_sw\", 32)",
            "shm_put(\"t_sw\", 0, 42)",
            "sleep(3000)",
            "shm_free(\"t_sw\")",
        ]
        .join("
"),
    )
    .unwrap();
    // Sonde : refs (sans attacher) → sweep (attache+réclame) → refs.
    std::fs::write(
        d.join("s.juv"),
        [
            "print(shm_refs(\"t_sw\"))",
            "print(shm_sweep(\"t_sw\"))",
            "print(shm_refs(\"t_sw\"))",
            "shm_close(\"t_sw\")",
        ]
        .join("
"),
    )
    .unwrap();
    let mut w = Command::new(juv())
        .args(["run", "w.juv"])
        .current_dir(&d)
        .spawn()
        .unwrap();
    // L'attacheur lit puis MEURT sans close (fin de script) —
    // retry : shm_init du writer peut tarder sous charge.
    let mut out = String::new();
    for _ in 0..10 {
        std::thread::sleep(std::time::Duration::from_millis(400));
        let a = Command::new(juv())
            .args(["run", "a.juv"])
            .current_dir(&d)
            .output()
            .unwrap();
        out = String::from_utf8_lossy(&a.stdout).trim().to_string();
        if out == "42" {
            break;
        }
    }
    assert_eq!(out, "42");
    let s = Command::new(juv())
        .args(["run", "s.juv"])
        .current_dir(&d)
        .output()
        .unwrap();
    let out = String::from_utf8_lossy(&s.stdout);
    // refs 2 (w + fantôme) → sweep attache (3) réclame 1 → 2 (w+s).
    assert_eq!(out.trim(), "2
1
2", "stdout: {out}");
    w.wait().ok();
    std::fs::remove_dir_all(&d).ok();
}
