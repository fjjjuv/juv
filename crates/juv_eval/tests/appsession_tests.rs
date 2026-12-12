//! M9 — session applicative : le module tourne sur son thread, les
//! hooks de cycle de vie appellent les fns Juv correspondantes.

use juv_eval::AppSession;

fn tmpdir(tag: &str) -> std::path::PathBuf {
    std::env::temp_dir().join(format!("juvsess-{}-{tag}", std::process::id()))
}

fn wait_file(p: &std::path::Path) -> String {
    for _ in 0..200 {
        if let Ok(s) = std::fs::read_to_string(p) {
            return s;
        }
        std::thread::sleep(std::time::Duration::from_millis(20));
    }
    panic!("expected file missing: {}", p.display());
}

#[test]
fn session_hooks_fire() {
    let dir = tmpdir("t1");
    std::fs::create_dir_all(&dir).unwrap();
    let d = dir.display().to_string().replace('\\', "/");
    std::fs::write(
        dir.join("main.juv"),
        format!(
            "def on_pause():\n    write_file(\"{d}/PAUSED.txt\", \"p\")\n\n\
             def on_resume():\n    write_file(\"{d}/RESUMED.txt\", \"r\")\n\n\
             write_file(\"{d}/BOOT.txt\", \"b\")\n"
        ),
    )
    .unwrap();
    let sess = AppSession::start(&dir, "main.juv").unwrap();
    assert_eq!(wait_file(&dir.join("BOOT.txt")), "b"); // body ran
    sess.hook("on_pause");
    assert_eq!(wait_file(&dir.join("PAUSED.txt")), "p"); // hook → fn Juv
    sess.hook("on_resume");
    assert_eq!(wait_file(&dir.join("RESUMED.txt")), "r");
    sess.hook("missing"); // undefined hook → silent no-op
    sess.stop();
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn session_boot_error() {
    let dir = tmpdir("t2");
    std::fs::create_dir_all(&dir).unwrap();
    // main missing → Err at boot (no ghost thread)
    assert!(AppSession::start(&dir, "main.juv").is_err());
    let _ = std::fs::remove_dir_all(&dir);
}
