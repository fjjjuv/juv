//! Écrivain ZIP minimal (store, pas de compression) — suffisant pour
//! `.apk` (entrées acceptées en store) et `.ipa`. Zéro dépendance :
//! en-têtes locaux + répertoire central écrits à la main.

pub struct Entry {
    pub name: String,
    pub data: Vec<u8>,
}

impl Entry {
    pub fn new(name: impl Into<String>, data: Vec<u8>) -> Self {
        Self { name: name.into(), data }
    }
}

/// CRC-32 (table générée une fois — polynôme IEEE).
fn crc32(d: &[u8]) -> u32 {
    static mut T: [u32; 256] = [0; 256];
    static ONCE: std::sync::Once = std::sync::Once::new();
    ONCE.call_once(|| unsafe {
        for i in 0..256u32 {
            let mut c = i;
            for _ in 0..8 {
                c = if c & 1 != 0 { 0xEDB88320 ^ (c >> 1) } else { c >> 1 };
            }
            T[i as usize] = c;
        }
    });
    let mut c = !0u32;
    for &b in d {
        c = unsafe { T[((c ^ b as u32) & 0xFF) as usize] } ^ (c >> 8);
    }
    !c
}

fn u16le(v: &mut Vec<u8>, x: u16) {
    v.extend_from_slice(&x.to_le_bytes());
}
fn u32le(v: &mut Vec<u8>, x: u32) {
    v.extend_from_slice(&x.to_le_bytes());
}

/// Construit un ZIP en mémoire : `entries` en mode STORE.
/// `align` > 0 → pad chaque en-tête local pour aligner le champ data
/// (exigence `.so` non compressé page-aligné dans un .apk).
pub fn build(entries: &[Entry], align: usize) -> Vec<u8> {
    let mut out = Vec::new();
    let mut central = Vec::new();
    for e in entries {
        let name = e.name.as_bytes();
        let crc = crc32(&e.data);
        let off = out.len() as u32;
        let mut extra: Vec<u8> = Vec::new();
        if align > 0 {
            // champ extra `0xFFFF` de remplissage pour aligner data
            let base = out.len() + 30 + name.len() + 4;
            let pad = (align - (base % align)) % align;
            u16le(&mut extra, 0xFFFF);
            u16le(&mut extra, pad as u16);
            extra.extend(std::iter::repeat(0u8).take(pad));
        }
        // en-tête local
        u32le(&mut out, 0x04034b50);
        u16le(&mut out, 20);
        u16le(&mut out, 0x0800); // UTF-8
        u16le(&mut out, 0); // store
        u16le(&mut out, 0);
        u16le(&mut out, 0);
        u32le(&mut out, crc);
        u32le(&mut out, e.data.len() as u32);
        u32le(&mut out, e.data.len() as u32);
        u16le(&mut out, name.len() as u16);
        u16le(&mut out, extra.len() as u16);
        out.extend_from_slice(name);
        out.extend_from_slice(&extra);
        out.extend_from_slice(&e.data);
        // répertoire central
        u32le(&mut central, 0x02014b50);
        u16le(&mut central, 20);
        u16le(&mut central, 20);
        u16le(&mut central, 0x0800);
        u16le(&mut central, 0);
        u16le(&mut central, 0);
        u16le(&mut central, 0);
        u32le(&mut central, crc);
        u32le(&mut central, e.data.len() as u32);
        u32le(&mut central, e.data.len() as u32);
        u16le(&mut central, name.len() as u16);
        u16le(&mut central, extra.len() as u16);
        u16le(&mut central, 0); // comment len
        u16le(&mut central, 0); // disk start
        u16le(&mut central, 0); // internal attrs
        u32le(&mut central, 0); // external attrs
        u32le(&mut central, off);
        central.extend_from_slice(name);
        central.extend_from_slice(&extra);
    }
    let cd_off = out.len() as u32;
    out.extend_from_slice(&central);
    // fin de répertoire central
    u32le(&mut out, 0x06054b50);
    u16le(&mut out, 0);
    u16le(&mut out, 0);
    u16le(&mut out, entries.len() as u16);
    u16le(&mut out, entries.len() as u16);
    u32le(&mut out, central.len() as u32);
    u32le(&mut out, cd_off);
    u16le(&mut out, 0);
    out
}
