//! Host Wasm maison (T2) — globales importées : registre
//! `wasm_setg`, convention `__stack_pointer` = haut de mémoire,
//! écriture directe sur instance vivante.

use juv_eval::wasm;
use juv_eval::Value;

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
        .join(format!("juv_wasm4_{}_{}", std::process::id(), tag));
    std::fs::create_dir_all(&d).unwrap();
    d
}

/// `g()->i32` : `global.get 0` ; import `(env.<nm> i32 mut)`.
fn gimp_wasm(nm: &str) -> Vec<u8> {
    let mut m = H.to_vec();
    m.extend(sec(1, b"\x01\x60\x00\x01\x7f"));
    let mut im = vec![1];
    im.extend(name("env"));
    im.extend(name(nm));
    im.extend(b"\x03\x7f\x01");
    m.extend(sec(2, &im));
    m.extend(sec(3, b"\x01\x00"));
    m.extend(sec(5, b"\x01\x00\x01"));
    let mut e = vec![1];
    e.extend(name("g"));
    e.extend(b"\x00\x00");
    m.extend(sec(7, &e));
    m.extend(sec(10, b"\x01\x04\x00\x23\x00\x0b"));
    m
}

fn num(path: &str) -> f64 {
    match wasm::call(path, "g", &[], false).unwrap() {
        juv_eval::json_parse::Json::Num(n) => n,
        _ => panic!("num attendu"),
    }
}

#[test]
fn imported_globals() {
    // `wasm_setg` avant instanciation → valeur au premier appel.
    let d = dir("g");
    let p = d.join("g.wasm");
    std::fs::write(&p, gimp_wasm("sp")).unwrap();
    let ps = p.to_str().unwrap();
    wasm::set_global(ps, "sp", &Value::Int(4242), 0).unwrap();
    assert_eq!(num(ps), 4242.0);
    // instance vivante : écriture directe visible à l'appel
    // suivant (mémoire des globales partagée).
    wasm::set_global(ps, "sp", &Value::Int(7), 0).unwrap();
    assert_eq!(num(ps), 7.0);
    // `__stack_pointer` : convention hôte = haut de mémoire.
    let d2 = dir("s");
    let p2 = d2.join("s.wasm");
    std::fs::write(&p2, gimp_wasm("__stack_pointer")).unwrap();
    assert_eq!(num(p2.to_str().unwrap()), 65536.0);
    // nom non importé sur instance vivante → erreur propre
    assert!(wasm::set_global(ps, "absent", &Value::Int(1), 0).is_err());
}
