//! Minimal ZIP writer (store, no compression) — enough for
//! `.apk` (entrées acceptées en store) et `.ipa`. Zéro dépendance :
//! local headers + central directory written by hand.

pub struct Entry {
    pub name: String,
    pub data: Vec<u8>,
}

impl Entry {
    pub fn new(name: impl Into<String>, data: Vec<u8>) -> Self {
        Self { name: name.into(), data }
    }
}

/// CRC-32 (table generated once — IEEE polynomial).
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

/// Une entrée posée à l'offset `off` du zip : (local header+data,
/// record de répertoire central). `align` > 0 → `0xFFFF` filler
/// extra field pour aligner la donnée (`.so` : page-aligned STORE).
pub(crate) fn entry_bytes(off: u32, e: &Entry, align: usize) -> (Vec<u8>, Vec<u8>) {
    let name = e.name.as_bytes();
    let crc = crc32(&e.data);
    let mut extra: Vec<u8> = Vec::new();
    if align > 0 {
        // `0xFFFF` filler extra field to align data
        let base = off as usize + 30 + name.len() + 4;
        let pad = (align - (base % align)) % align;
        u16le(&mut extra, 0xFFFF);
        u16le(&mut extra, pad as u16);
        extra.extend(std::iter::repeat(0u8).take(pad));
    }
    let mut local = Vec::new();
    u32le(&mut local, 0x04034b50);
    u16le(&mut local, 20);
    u16le(&mut local, 0x0800); // UTF-8
    u16le(&mut local, 0); // store
    u16le(&mut local, 0);
    u16le(&mut local, 0);
    u32le(&mut local, crc);
    u32le(&mut local, e.data.len() as u32);
    u32le(&mut local, e.data.len() as u32);
    u16le(&mut local, name.len() as u16);
    u16le(&mut local, extra.len() as u16);
    local.extend_from_slice(name);
    local.extend_from_slice(&extra);
    local.extend_from_slice(&e.data);
    let mut central = Vec::new();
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
    (local, central)
}

/// End-of-central-directory record.
pub(crate) fn eocd(count: u16, central_len: u32, cd_off: u32) -> Vec<u8> {
    let mut v = Vec::new();
    u32le(&mut v, 0x06054b50);
    u16le(&mut v, 0);
    u16le(&mut v, 0);
    u16le(&mut v, count);
    u16le(&mut v, count);
    u32le(&mut v, central_len);
    u32le(&mut v, cd_off);
    u16le(&mut v, 0);
    v
}

/// Construit un ZIP en mémoire : `entries` en mode STORE.
/// `align` > 0 → pad each local header to align the data field
/// (`.so` requirement: uncompressed page-aligned inside an .apk).
pub fn build(entries: &[Entry], align: usize) -> Vec<u8> {
    let mut out = Vec::new();
    let mut central = Vec::new();
    for e in entries {
        let (l, c) = entry_bytes(out.len() as u32, e, align);
        central.extend_from_slice(&c);
        out.extend_from_slice(&l);
    }
    let cd_off = out.len() as u32;
    out.extend_from_slice(&central);
    out.extend_from_slice(&eocd(entries.len() as u16, central.len() as u32, cd_off));
    out
}
