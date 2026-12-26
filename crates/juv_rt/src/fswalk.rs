//! `walk(dir[, pat])` — récursif, équivalent `os.walk` :
//! une liste de triplets `[dossier, [sous-dossiers], [fichiers]]`
//! pour `dir` puis chaque sous-dossier (pré-ordre, trié par
//! nom à chaque niveau). `pat` optionnel filtre les noms de
//! fichiers via le glob `*`/`?` maison (`fsfns::star`).

use crate::RtValue;
use std::path::Path;

/// Pousses le triplet du niveau courant puis descend dans
/// chaque sous-dossier (noms relatifs, comme `os.walk`).
fn rec(dir: &Path, base: &str, pat: &str, out: &mut Vec<RtValue>) -> Result<(), String> {
    let rd = std::fs::read_dir(dir).map_err(|e| format!("walk({base}): {e}"))?;
    let mut es: Vec<_> = rd.filter_map(|e| e.ok()).collect();
    es.sort_by_key(|e| e.file_name());
    let (mut dirs, mut files) = (Vec::new(), Vec::new());
    for e in es {
        let p = e.path();
        let n = e.file_name().to_string_lossy().into_owned();
        if p.is_dir() {
            dirs.push((n, p));
        } else if crate::fsfns::star(pat, &n) {
            files.push(RtValue::Str(n));
        }
    }
    out.push(RtValue::list(vec![
        RtValue::Str(dir.to_string_lossy().into_owned()),
        RtValue::list(dirs.iter().map(|(n, _)| RtValue::Str(n.clone())).collect()),
        RtValue::list(files),
    ]));
    for (_, p) in dirs {
        rec(&p, base, pat, out)?;
    }
    Ok(())
}

pub fn walk(dir: &str, pat: &str) -> Result<Vec<RtValue>, String> {
    let mut out = Vec::new();
    rec(Path::new(dir), dir, pat, &mut out)?;
    Ok(out)
}
