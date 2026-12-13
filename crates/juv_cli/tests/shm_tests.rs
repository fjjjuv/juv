//! T1 shm — block transfers: `shm_put("t", off, [ints])` writes
//! `[len|data…]` in raw i64 cells (memmove, zero serialization)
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

/// Block written/reread in the same process + clean errors.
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

/// Block written by one process, reread by another — the segment
/// lives as long as the writer holds it (true inter-proc zero-copy).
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
    // Le writer peut mettre >1s à créer le segment sur runner
    // chargé (macOS) → retry jusqu'au résultat attendu.
    let mut out = String::new();
    let mut ok = false;
    for _ in 0..15 {
        std::thread::sleep(std::time::Duration::from_millis(500));
        let o = Command::new(juv())
            .args(["run", "r.juv"])
            .current_dir(&d)
            .output()
            .unwrap();
        out = String::from_utf8_lossy(&o.stdout).to_string();
        if o.status.success() && out.contains("[100, 200]") && out.contains("200") {
            ok = true;
            break;
        }
    }
    w.wait().ok();
    assert!(ok, "reader: {out}");
    std::fs::remove_dir_all(&d).ok();
}

/// Reference counter (header @16): creator = 1, each
/// attach +1, `shm_close` −1 — observed across processes.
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
    // Même raison que block_cross_process : retry du reader.
    let mut out = String::new();
    let mut ok = false;
    for _ in 0..15 {
        std::thread::sleep(std::time::Duration::from_millis(500));
        let o = Command::new(juv())
            .args(["run", "r.juv"])
            .current_dir(&d)
            .output()
            .unwrap();
        out = String::from_utf8_lossy(&o.stdout).to_string();
        if o.status.success() && out.contains("[5]\n2\n1") {
            ok = true;
            break;
        }
    }
    w.wait().ok();
    // reader: attached → refs 2; its close leaves 1 (writer).
    assert!(ok, "stdout: {out}");
    std::fs::remove_dir_all(&d).ok();
}

/// `shm_free`: forced release — local attach removed,
/// a later `shm_*` fails "segment missing".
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

/// Arrow/TMAD typed layout `['TM'|dtype|ndim|dims|data]`:
/// int / f64 (promotion), n-dim, scalar, clean errors.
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

/// `shm_sweep`: a process attached WITHOUT `shm_close` (killed)
/// leaves refs>0 — the sweep detects the dead pid (registry @24)
/// and reclaims the ghost attachment.
#[test]
fn sweep_dead_pid() {
    let d = dir("sweep");
    // Ephemeral attacher: attach (refs+1, pid slot) then exits.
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
            "sleep(8000)",
            "shm_free(\"t_sw\")",
        ]
        .join("
"),
    )
    .unwrap();
    // Probe: refs (without attaching) → sweep (attach+reclaim) → refs.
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
    // The attacher reads then DIES without close (end of script) —
    // retry : shm_init du writer peut tarder sous charge.
    let mut out = String::new();
    for _ in 0..20 {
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
    // refs 2 (w + ghost) → sweep attaches (3) reclaims 1 → 2 (w+s).
    assert_eq!(out.trim(), "2
1
2", "stdout: {out}");
    w.wait().ok();
    std::fs::remove_dir_all(&d).ok();
}
