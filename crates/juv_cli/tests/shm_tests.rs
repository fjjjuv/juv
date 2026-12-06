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
    assert!(out.contains("hors 64"), "stdout: {out}");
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
