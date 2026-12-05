//! Tests golden end-to-end : chaque `tests/golden/*.juv` est exécuté
//! par le vrai binaire `juv` et sa sortie est comparée à `.expected`.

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
            .expect("fichier .expected manquant")
            .replace("\r\n", "\n");

        let out = Command::new(env!("CARGO_BIN_EXE_juv"))
            .arg("run")
            .arg(&path)
            .output()
            .expect("échec lancement juv");

        assert!(
            out.status.success(),
            "{path:?} a échoué: {}",
            String::from_utf8_lossy(&out.stderr)
        );
        let got = String::from_utf8_lossy(&out.stdout).replace("\r\n", "\n");
        assert_eq!(got, expected, "sortie incorrecte pour {path:?}");
        tested += 1;
    }
    assert!(tested >= 3, "trop peu de tests golden trouvés");
}
