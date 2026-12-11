//! `juv eclore <file.juvgerm>` — I-7 suite : **éclosion** du germe.
//! The embedded `.gspdb` (graph + accumulated traces) is dropped next to
//! the germ → the next `juv run` crystallizes FOR THAT CPU (C8:
//! `.gspdb` present → automatic native compilation, no flag).
//! "CPU-optimal at install time": traces travel inside
//! the seed, specialization is rebuilt on the target machine —
//! a germ traced on i7-870 hatches into a fresh crystal on ARM.

use std::path::Path;

pub fn eclore(path: Option<&String>) -> i32 {
    let Some(path) = path else {
        eprintln!("{}", juv_rt::terr!(".juvgerm file missing", "fichier .juvgerm manquant"));
        return 2;
    };
    let p = Path::new(path);
    let bytes = match std::fs::read(p) {
        Ok(b) => b,
        Err(e) => {
            eprintln!("{}", juv_rt::terr!("read {}: {e}", "lecture {}: {e}", p.display()));
            return 1;
        }
    };
    // Manifeste texte : `JUVGERM1\n|meta|...\n|gspdb|N\n` + N octets.
    if !bytes.starts_with(b"JUVGERM1\n") {
        eprintln!("{}", juv_rt::terr!("{} is not a germ (magic JUVGERM1 missing)", "{} n'est pas un germe (magic JUVGERM1 absent)", p.display()));
        return 1;
    }
    let head_end = match find_gspdb_line(&bytes) {
        Some((e, n)) => (e, n),
        None => {
            eprintln!("{}", juv_rt::terr!("incomplete germ: missing |gspdb|N line", "germe incomplet : ligne |gspdb|N absente"));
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
        eprintln!("{}", juv_rt::terr!("write failed {}: {e}", "échec écriture {}: {e}", dst.display()));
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
    println!("{}", juv_rt::terr!(
        "hatch → {} ({} o) — `juv run` will crystallize for {cpu}", "éclosion → {} ({} o) — `juv run` cristallisera pour {cpu}",
        dst.display(),
        blob.len()
    ));
    0
}

/// Finds the `|gspdb|N\n` line; returns (blob offset, N).
fn find_gspdb_line(b: &[u8]) -> Option<(usize, usize)> {
    let key = b"|gspdb|";
    let at = b.windows(key.len()).position(|w| w == key)?;
    let num_start = at + key.len();
    let num_end = b[num_start..].iter().position(|&c| c == b'\n')? + num_start;
    let n = std::str::from_utf8(&b[num_start..num_end]).ok()?.parse().ok()?;
    Some((num_end + 1, n))
}
