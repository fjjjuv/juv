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

/// `()->i32` `gs` : i32.const 8 ; data[8] = "salut\0".
fn str_wasm() -> Vec<u8> {
    let mut m = H.to_vec();
    m.extend(sec(1, b"\x01\x60\x00\x01\x7f"));
    m.extend(sec(3, b"\x01\x00"));
    m.extend(sec(5, b"\x01\x00\x01"));
    let mut e = vec![1];
    e.extend(name("gs"));
    e.extend(b"\x00\x00");
    m.extend(sec(7, &e));
    m.extend(sec(10, b"\x01\x04\x00\x41\x08\x0b"));
    m.extend(sec(11, b"\x01\x00\x41\x08\x0b\x06salut\x00"));
    m
}

#[test]
fn exposed_mem_read_write() {
    // mémoire exposée : écriture Juv visible par l'appel suivant.
    let d = dir("mem");
    let p = d.join("s.wasm");
    std::fs::write(&p, str_wasm()).unwrap();
    let ps = p.to_str().unwrap().to_string();
    let j = wasm::mem_read(&ps, 8, 5, 0).unwrap();
    assert!(matches!(&j, juv_eval::Value::Str(s) if s == "salut"));
    wasm::mem_write(&ps, 8, "yooooo", 0).unwrap();
    let j = wasm::call(&ps, "gs", &[], true).unwrap();
    assert!(matches!(&j, juv_eval::json_parse::Json::Str(s) if s == "yooooo"));
    assert!(wasm::mem_read(&ps, 8, 999999, 0).is_err());
    assert!(wasm::mem_write(&ps, 65530, "trop long", 0).is_err());
}

/// Table funcref [add10, mul2, disp] + `disp(i,x)` =
/// `call_indirect ty:(i32)->i32` — pointeurs de fonction.
fn tab_wasm() -> Vec<u8> {
    let mut m = H.to_vec();
    m.extend(sec(1, b"\x02\x60\x01\x7f\x01\x7f\x60\x02\x7f\x7f\x01\x7f"));
    m.extend(sec(3, b"\x03\x00\x00\x01"));
    m.extend(sec(4, b"\x01\x70\x00\x03"));
    let mut e = vec![1];
    e.extend(name("disp"));
    e.extend(b"\x00\x02");
    m.extend(sec(7, &e));
    m.extend(sec(9, b"\x01\x00\x41\x00\x0b\x03\x00\x01\x02"));
    m.extend(sec(10, b"\x03\x07\x00\x20\x00\x41\x0a\x6a\x0b\
        \x07\x00\x20\x00\x41\x02\x6c\x0b\
        \x09\x00\x20\x01\x20\x00\x11\x00\x00\x0b"));
    m
}

#[test]
fn call_indirect_table() {
    let d = dir("tab");
    let p = d.join("t.wasm");
    std::fs::write(&p, tab_wasm()).unwrap();
    let ps = p.to_str().unwrap();
    let go = |a: i64, b: i64| {
        wasm::call(ps, "disp", &[juv_eval::Value::Int(a),
            juv_eval::Value::Int(b)], false).unwrap()
    };
    assert!(matches!(go(0, 5), juv_eval::json_parse::Json::Num(n) if n == 15.0));
    assert!(matches!(go(1, 5), juv_eval::json_parse::Json::Num(n) if n == 10.0));
    // index 2 = `disp` : ty (i32,i32)->i32 ≠ (i32)->i32 → signature
    assert!(wasm::call(ps, "disp",
        &[juv_eval::Value::Int(2), juv_eval::Value::Int(5)], false).is_err());
    // index 3 : hors table → erreur propre
    assert!(wasm::call(ps, "disp",
        &[juv_eval::Value::Int(3), juv_eval::Value::Int(5)], false).is_err());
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
