//! Ajout d'entrées STOCKÉES+alignées à un ZIP existant (N65) —
//! `aapt add` ignore `-0` et déflate toujours les gros fichiers :
//! le `.so` d'un .apk doit être non-compressé + page-aligné (mmap
//! direct par le loader Android). EOCD localisé → tronquer au
//! répertoire central → poser les entrées → réécrire central+EOCD.

use crate::zipw::{self, Entry};
use std::path::Path;

/// Append `entries` (STORE + `0xFFFF`-pad `align`) au zip `path`.
/// Les records centraux existants sont recopiés tels quels — les
/// offsets des entrées déjà présentes restent valides (rien n'est
/// réécrit avant `cd_off`).
pub fn add_stored(path: &Path, entries: &[Entry], align: usize) -> Result<(), String> {
    let mut z = std::fs::read(path)
        .map_err(|e| juv_rt::terr!("zip read {}: {e}", "lecture zip {} : {e}", path.display()))?;
    // EOCD : signature `PK\x05\x06` dans les 64 Ko de fin
    // (commentaire éventuel — la dernière occurrence est prise).
    let base = z.len().saturating_sub(65557);
    let eocd = (base..z.len().saturating_sub(3))
        .rev()
        .find(|&i| z[i..i + 4] == [0x50, 0x4b, 0x05, 0x06])
        .ok_or(juv_rt::terr!("zip: EOCD not found", "zip : EOCD introuvable"))?;
    let le = |o: usize, n: usize| -> usize {
        (0..n).fold(0usize, |v, k| v | ((z[eocd + o + k] as usize) << (8 * k)))
    };
    let (count, cd_size, cd_off) = (le(10, 2) as u16, le(12, 4), le(16, 4));
    let old_cd = z[cd_off..cd_off + cd_size].to_vec();
    // Les nouvelles entrées se posent là où commençait le central.
    z.truncate(cd_off);
    let mut central = old_cd;
    for e in entries {
        let (l, c) = zipw::entry_bytes(z.len() as u32, e, align);
        central.extend_from_slice(&c);
        z.extend_from_slice(&l);
    }
    let new_cd_off = z.len() as u32;
    z.extend_from_slice(&central);
    let n = count + entries.len() as u16;
    z.extend_from_slice(&zipw::eocd(n, central.len() as u32, new_cd_off));
    std::fs::write(path, &z)
        .map_err(|e| juv_rt::terr!("zip write {}: {e}", "écriture zip {} : {e}", path.display()))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// `.so` ajouté à un zip existant → STORE (méthode 0) et data
    /// page-alignée 4096 — les entrées déjà présentes survivent.
    #[test]
    fn appended_so_is_stored_and_page_aligned() {
        let d = std::env::temp_dir().join(format!("juvzw{}", std::process::id()));
        std::fs::create_dir_all(&d).unwrap();
        let apk = d.join("t.apk");
        std::fs::write(&apk, zipw::build(&[Entry::new("a.txt", b"x".to_vec())], 0)).unwrap();
        let so = vec![7u8; 5000];
        add_stored(&apk, &[Entry::new("lib/arm64-v8a/libjuv.so", so)], 4096).unwrap();
        let z = std::fs::read(&apk).unwrap();
        // local header du .so : méthode 0 (STORE)
        let nm = b"lib/arm64-v8a/libjuv.so";
        let lh = z.windows(nm.len()).position(|w| w == nm).unwrap();
        let hdr = lh - 30; // début du local header (30 avant le nom)
        assert_eq!(&z[hdr..hdr + 4], &[0x50, 0x4b, 0x03, 0x04]);
        assert_eq!(&z[hdr + 8..hdr + 10], &[0, 0]); // méthode STORE
        let extra_len = u16::from_le_bytes(z[hdr + 28..hdr + 30].try_into().unwrap()) as usize;
        let data_off = lh + nm.len() + extra_len;
        assert_eq!(data_off % 4096, 0, "data pas page-alignée ({data_off})");
        assert!(z[..].windows(5).any(|w| w == b"a.txt"));
        // EOCD valide : cd_off pointe sur un record central (PK\x01\x02).
        let e = z.len() - 22;
        let cdo = u32::from_le_bytes(z[e + 16..e + 20].try_into().unwrap()) as usize;
        assert_eq!(&z[cdo..cdo + 4], &[0x50, 0x4b, 0x01, 0x02]);
        assert_eq!(u16::from_le_bytes(z[e + 10..e + 12].try_into().unwrap()), 2);
        std::fs::remove_dir_all(&d).ok();
    }
}
