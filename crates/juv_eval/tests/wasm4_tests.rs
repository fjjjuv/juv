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

/// `pair(x)->(i32,i32)` : `x`, `x*2` — multi-valeurs → liste.
fn pair_wasm() -> Vec<u8> {
    let mut m = H.to_vec();
    m.extend(sec(1, b"\x01\x60\x01\x7f\x02\x7f\x7f"));
    m.extend(sec(3, b"\x01\x00"));
    let mut e = vec![1];
    e.extend(name("pair"));
    e.extend(b"\x00\x00");
    m.extend(sec(7, &e));
    m.extend(sec(10, b"\x01\x09\x00\x20\x00\x20\x00\x41\x02\x6c\x0b"));
    m
}

#[test]
fn multi_value_results() {
    let d = dir("mv");
    let p = d.join("p.wasm");
    std::fs::write(&p, pair_wasm()).unwrap();
    let j = wasm::call(p.to_str().unwrap(), "pair",
        &[Value::Int(21)], false).unwrap();
    assert!(matches!(&j, juv_eval::json_parse::Json::Arr(xs)
        if xs.len() == 2));
}

/// f0=`init` (section start) : `i32.store8 [0]='A'` ;
/// f1=`g` : `i32.load8_u 0` — l'init a tourné à l'instanciation.
fn start_wasm() -> Vec<u8> {
    let mut m = H.to_vec();
    m.extend(sec(1, b"\x02\x60\x00\x00\x60\x00\x01\x7f"));
    m.extend(sec(3, b"\x02\x00\x01"));
    m.extend(sec(5, b"\x01\x00\x01"));
    let mut e = vec![1];
    e.extend(name("g"));
    e.extend(b"\x00\x01");
    m.extend(sec(7, &e));
    m.extend(sec(8, b"\x00"));
    m.extend(sec(10, b"\x02\x0a\x00\x41\x00\x41\xc1\x00\x3a\x00\x00\x0b\
        \x07\x00\x41\x00\x2d\x00\x00\x0b"));
    m
}

#[test]
fn start_section_runs_init() {
    let d = dir("st");
    let p = d.join("s.wasm");
    std::fs::write(&p, start_wasm()).unwrap();
    let j = wasm::call(p.to_str().unwrap(), "g", &[], false).unwrap();
    assert!(matches!(j, juv_eval::json_parse::Json::Num(n) if n == 65.0));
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
