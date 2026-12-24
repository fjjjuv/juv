//! Golden end-to-end tests: each `tests/golden/*.juv` is run
//! by the real `juv` binary and its output compared to `.expected`.

use std::path::{Path, PathBuf};
use std::process::Command;

fn golden_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../tests/golden")
}

#[test]
fn golden_files_match_expected() {
    let dir = golden_dir();
    let mut tested = 0;
    for entry in std::fs::read_dir(&dir).unwrap() {
        let path = entry.unwrap().path();
        if path.extension().and_then(|e| e.to_str()) != Some("juv") {
            continue;
        }
        let expected = std::fs::read_to_string(path.with_extension("expected"))
            .expect("missing .expected file")
            .replace("\r\n", "\n");

        let out = Command::new(env!("CARGO_BIN_EXE_juv"))
            .arg("run")
            .arg(&path)
            .env("JUV_LANG", "en")
            .env("JUV_CRYSTAL_AUTO", "0")
            .output()
            .expect("juv launch failed");

        assert!(
            out.status.success(),
            "{path:?} failed: {}",
            String::from_utf8_lossy(&out.stderr)
        );
        let got = String::from_utf8_lossy(&out.stdout).replace("\r\n", "\n");
        assert_eq!(got, expected, "wrong output for {path:?}");
        tested += 1;
    }
    assert!(tested >= 3, "too few golden tests found");
}
