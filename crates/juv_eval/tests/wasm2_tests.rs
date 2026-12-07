//! Host Wasm maison (T2) — imports hôtes : `_start` WASI-lite
/// appelant `wasi_snapshot_preview1.fd_write` (iovecs mémoire →
/// stdout) — la chaîne d'import tient sans Node.

use juv_eval::wasm;

const H: &[u8] = b"\0asm\x01\0\0\0";

fn sec(id: u8, pay: &[u8]) -> Vec<u8> {
    let mut v = vec![id, pay.len() as u8];
    v.extend_from_slice(pay);
    v
}
fn name(s: &str) -> Vec<u8> {
    let mut v = vec![s.len() as u8];
    v.extend_from_slice(s.as_bytes());
    v
}
fn dir(tag: &str) -> std::path::PathBuf {
    let d = std::env::temp_dir()
        .join(format!("juv_wasm2_{}_{}", std::process::id(), tag));
    std::fs::create_dir_all(&d).unwrap();
    d
}

/// Module `_start` : importe `fd_write`, mémoire 1 page, iovec
/// [ptr=8,len=6]@0 + "hello\n"@8, corps `fd_write(1,0,1,20); drop`.
fn wasi_wasm() -> Vec<u8> {
    let mut m = H.to_vec();
    m.extend(sec(1, b"\x02\x60\x00\x00\x60\x04\x7f\x7f\x7f\x7f\x01\x7f"));
    let mut im = vec![1];
    im.extend(name("wasi_snapshot_preview1"));
    im.extend(name("fd_write"));
    im.extend(b"\x00\x01");
    m.extend(sec(2, &im));
    m.extend(sec(3, b"\x01\x00"));
    m.extend(sec(5, b"\x01\x00\x01"));
    let mut e = vec![2];
    e.extend(name("_start"));
    e.extend(b"\x00\x01");
    e.extend(name("memory"));
    e.extend(b"\x02\x00");
    m.extend(sec(7, &e));
    let body = b"\x00\x41\x01\x41\x00\x41\x01\x41\x14\x10\x00\x1a\x0b";
    let mut c = vec![1, body.len() as u8];
    c.extend(body);
    m.extend(sec(10, &c));
    m.extend(sec(11, b"\x02\x00\x41\x00\x0b\x08\x08\x00\x00\x00\x06\x00\x00\x00\
        \x00\x41\x08\x0b\x06hello\n"));
    m
}

#[test]
fn wasi_fd_write_import() {
    let d = dir("wasi");
    let p = d.join("w.wasm");
    std::fs::write(&p, wasi_wasm()).unwrap();
    // `_start` → fd_write(1, iov@0, 1, nwr@20) : "hello\n" sorti
    // sur stdout, retour Null.
    let j = wasm::call(p.to_str().unwrap(), "_start", &[], false).unwrap();
    assert!(matches!(j, juv_eval::json_parse::Json::Null));
}
