//! `juv eclore <file.juvgerm>` — I-7 suite : **éclosion** du germe.
//! Le `.gspdb` embarqué (graphe + traces accumulées) est posé à côté
//! du germe → le prochain `juv run` cristallise POUR CE CPU (C8 :
//! `.gspdb` présent → compilation native automatique, sans flag).
//! « Optimal-par-CPU à l'installation » : les traces voyagent dans
//! la graine, la spécialisation se refait sur la machine cible —
//! un germe tracé sur i7-870 éclot en cristal neuf sur ARM.

use std::path::Path;

pub fn eclore(path: Option<&String>) -> i32 {
    let Some(path) = path else {
        eprintln!("fichier .juvgerm manquant");
        return 2;
    };
    let p = Path::new(path);
    let bytes = match std::fs::read(p) {
        Ok(b) => b,
        Err(e) => {
            eprintln!("lecture {}: {e}", p.display());
            return 1;
        }
    };
    // Manifeste texte : `JUVGERM1\n|meta|...\n|gspdb|N\n` + N octets.
    if !bytes.starts_with(b"JUVGERM1\n") {
        eprintln!("{} n'est pas un germe (magic JUVGERM1 absent)", p.display());
        return 1;
    }
    let head_end = match find_gspdb_line(&bytes) {
        Some((e, n)) => (e, n),
        None => {
            eprintln!("germe incomplet : ligne |gspdb|N absente");
            return 1;
        }
    };
    let (blob_start, want) = head_end;
    let blob = &bytes[blob_start..];
    if blob.len() != want {
        eprintln!(
            "germe tronqué : {} octets de gspdb, {} attendus",
            blob.len(),
            want
        );
        return 1;
    }
    let dst = p.with_extension("gspdb");
    if let Err(e) = std::fs::write(&dst, blob) {
        eprintln!("échec écriture {}: {e}", dst.display());
        return 1;
    }
    let cpu = format!("{}-{}", std::env::consts::ARCH, std::env::consts::OS);
    let meta = std::str::from_utf8(&bytes[..blob_start]).unwrap_or("");
    if let Some(mc) = meta.split("cpu=").nth(1).and_then(|s| s.split('|').next())
    {
        if mc != cpu {
            eprintln!(
                "note : germe tracé sur '{mc}', éclosion sur '{cpu}' — \
                 cristal re-spécialisé au prochain run"
            );
        }
    }
    println!(
        "éclosion → {} ({} o) — `juv run` cristallisera pour {cpu}",
        dst.display(),
        blob.len()
    );
    0
}

/// Cherche la ligne `|gspdb|N\n` ; retourne (offset du blob, N).
fn find_gspdb_line(b: &[u8]) -> Option<(usize, usize)> {
    let key = b"|gspdb|";
    let at = b.windows(key.len()).position(|w| w == key)?;
    let num_start = at + key.len();
    let num_end = b[num_start..].iter().position(|&c| c == b'\n')? + num_start;
    let n = std::str::from_utf8(&b[num_start..num_end]).ok()?.parse().ok()?;
    Some((num_end + 1, n))
}
