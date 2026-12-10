//! Exécutable auto-extractible (M9.2) — le binaire `juv` lit sa
//! propre queue : `[exe][JUVAPP1 u32 n (nom u32 len + u64 len
//! + octets)×n][u64 len payload]["JUVAPP1"]`. `juv build` l'écrit ;
//! `main` le détecte → extraction `.juvapp-<pid>/` → run.

use std::io::Write;
use std::path::{Path, PathBuf};

const MAGIC: &[u8; 8] = b"JUVAPP1\0";
const TAIL: usize = 16; // magic + u64 len

/// lit le payload embarqué de l'exe courant (None = pas un paquet).
/// O(16 o) quand absent : seule la queue est lue — `juv run`
/// normal ne paie pas le prix d'un exe complet.
pub fn payload() -> Option<Vec<(String, Vec<u8>)>> {
    use std::io::{Read, Seek, SeekFrom};
    let exe = std::env::current_exe().ok()?;
    let mut f = std::fs::File::open(&exe).ok()?;
    let flen = f.metadata().ok()?.len() as usize;
    if flen < TAIL {
        return None;
    }
    f.seek(SeekFrom::End(-(TAIL as i64))).ok()?;
    let mut tail = [0u8; TAIL];
    f.read_exact(&mut tail).ok()?;
    if &tail[8..] != MAGIC {
        return None;
    }
    let plen = u64::from_le_bytes(tail[..8].try_into().ok()?) as usize;
    let end = flen - TAIL;
    if plen > end {
        return None;
    }
    f.seek(SeekFrom::Start((end - plen) as u64)).ok()?;
    let mut buf = vec![0u8; plen];
    f.read_exact(&mut buf).ok()?;
    let mut cur = &buf[..];
    let n = u32::from_le_bytes(cur[..4].try_into().ok()?) as usize;
    cur = &cur[4..];
    let mut out = Vec::with_capacity(n);
    for _ in 0..n {
        let nl = u32::from_le_bytes(cur[..4].try_into().ok()?) as usize;
        let name = String::from_utf8_lossy(&cur[4..4 + nl]).into_owned();
        cur = &cur[4 + nl..];
        let dl = u64::from_le_bytes(cur[..8].try_into().ok()?) as usize;
        let data = cur[8..8 + dl].to_vec();
        cur = &cur[8 + dl..];
        out.push((name, data));
    }
    Some(out)
}

/// `juv build` — copie l'exe + payload de `files` (chemins relatifs).
pub fn write_payload(exe: &Path, out: &Path, files: &[(String, Vec<u8>)]) -> std::io::Result<()> {
    let mut body = Vec::with_capacity(64);
    body.extend_from_slice(&(files.len() as u32).to_le_bytes());
    for (n, d) in files {
        body.extend_from_slice(&(n.len() as u32).to_le_bytes());
        body.extend_from_slice(n.as_bytes());
        body.extend_from_slice(&(d.len() as u64).to_le_bytes());
        body.extend_from_slice(d);
    }
    let mut w = std::fs::File::create(out)?;
    std::io::copy(&mut std::fs::File::open(exe)?, &mut w)?;
    w.write_all(&body)?;
    w.write_all(&(body.len() as u64).to_le_bytes())?;
    w.write_all(MAGIC)?;
    drop(w);
    // Unix : File::create pose 0o644 — un binaire doit être exécutable.
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mut p = std::fs::metadata(out)?.permissions();
        p.set_mode(0o755);
        std::fs::set_permissions(out, p)?;
    }
    Ok(())
}

/// Extrait le payload dans un dossier temp → racine de l'app.
pub fn extract(files: &[(String, Vec<u8>)]) -> std::io::Result<PathBuf> {
    let dir = std::env::temp_dir().join(format!(".juvapp-{}", std::process::id()));
    if dir.exists() {
        std::fs::remove_dir_all(&dir)?;
    }
    for (n, d) in files {
        let p = dir.join(n);
        if let Some(par) = p.parent() {
            std::fs::create_dir_all(par)?;
        }
        std::fs::write(p, d)?;
    }
    Ok(dir)
}
