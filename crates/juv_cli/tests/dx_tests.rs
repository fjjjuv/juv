//! DX+M9 e2e — `timeout` tue vraiment (sleep interrompu, durée
//! bornée), `on_start` émis par le lanceur, `juv build windows`
//! produit un exe auto-extractible qui exécute l'app embarquée.

use std::process::Command;
use std::time::Instant;

fn juv() -> &'static str {
    env!("CARGO_BIN_EXE_juv")
}

fn dir(tag: &str) -> std::path::PathBuf {
    let d = std::env::temp_dir()
        .join(format!("juv_dx_{}_{}", std::process::id(), tag));
    std::fs::create_dir_all(&d).unwrap();
    d
}

#[test]
fn timeout_kills_sleep() {
    let d = dir("to");
    std::fs::write(
        d.join("t.juv"),
        "t0 = clock()\n\
         try:\n\
         \x20   timeout(lambda: sleep(9000), 150)\n\
         except:\n\
         \x20   print(\"interrompu\", clock() - t0 < 2.0)\n",
    )
    .unwrap();
    let t = Instant::now();
    let o = Command::new(juv())
        .args(["run", "t.juv"])
        .current_dir(&d)
        .output()
        .unwrap();
    std::fs::remove_dir_all(&d).ok();
    assert!(t.elapsed().as_secs() < 5, "sleep non interrompu");
    assert!(String::from_utf8_lossy(&o.stdout).contains("interrompu true"));
}

#[test]
fn on_start_hook_fires() {
    let d = dir("hk");
    std::fs::write(
        d.join("h.juv"),
        "def on_start():\n\
         \x20   print(\"[hook] start\")\n\
         print(\"corps\")\n",
    )
    .unwrap();
    let o = Command::new(juv())
        .args(["run", "h.juv"])
        .current_dir(&d)
        .output()
        .unwrap();
    std::fs::remove_dir_all(&d).ok();
    let out = String::from_utf8_lossy(&o.stdout);
    // on_start émis avant le corps du module (sémantique lanceur).
    assert!(out.find("[hook] start") < out.find("corps"), "{out}");
}

#[test]
#[cfg(windows)]
fn build_windows_self_extracting() {
    let d = dir("pk");
    std::fs::write(
        d.join("app.juv"),
        "app {\n\
         \x20   name = \"Mini App\"\n\
         \x20   id = \"com.juv.mini\"\n\
         \x20   main = \"src/main.juv\"\n\
         \x20   perms = [\"reseau\"]\n\
         }\n",
    )
    .unwrap();
    std::fs::create_dir_all(d.join("src")).unwrap();
    std::fs::write(
        d.join("src/main.juv"),
        "print(\"app embarquée:\", 21 * 2)\n",
    )
    .unwrap();
    let o = Command::new(juv())
        .args(["build", "windows"])
        .current_dir(&d)
        .output()
        .unwrap();
    assert!(o.status.success(), "{}", String::from_utf8_lossy(&o.stderr));
    let exe = d.join(".juvbuild/windows/Mini_App.exe");
    assert!(exe.exists(), "exe non produit");
    assert!(d.join(".juvbuild/windows/AndroidManifest.xml").exists());
    let r = Command::new(&exe).output().unwrap();
    std::fs::remove_dir_all(&d).ok();
    assert!(
        String::from_utf8_lossy(&r.stdout).contains("app embarquée: 42"),
        "{}",
        String::from_utf8_lossy(&r.stdout)
    );
}
