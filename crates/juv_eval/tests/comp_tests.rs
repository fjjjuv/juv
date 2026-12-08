//! Component Model v0 (T2) — binaire `\0asm 0x0d 0x00 0x01 0x00`
//! synthétisé : module core embarqué (sec 1) → instance feuille
//! (sec 2) → alias core func (sec 6) → export (sec 11) →
//! `wasm::call` résout et exécute via l'hôte maison.

use juv_eval::wasm;
use juv_rt::RtValue;

const H: &[u8] = b"\0asm\x01\0\0\0";
const HC: &[u8] = b"\0asm\x0d\0\x01\0";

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

/// `(i32,i32)->i32` `add` — même module que `wasm_tests`.
fn add_wasm() -> Vec<u8> {
    let mut m = H.to_vec();
    m.extend(sec(1, b"\x01\x60\x02\x7f\x7f\x01\x7f"));
    m.extend(sec(3, b"\x01\x00"));
    let mut e = vec![1];
    e.extend(name("add"));
    e.extend(b"\x00\x00");
    m.extend(sec(7, &e));
    let body = b"\x00\x20\x00\x20\x01\x6a\x0b";
    let mut c = vec![1, body.len() as u8];
    c.extend(body);
    m.extend(sec(10, &c));
    m
}

/// Composant minimal : `(component (core module $m) (core
/// instance $i (instantiate $m)) (alias export $i "add" (core
/// func)) (export "add" (core func 0)))`.
fn add_comp() -> Vec<u8> {
    let mut c = HC.to_vec();
    c.extend(sec(1, &add_wasm()));
    // sec 2 : 1 instance, instantiate module 0, 0 args.
    c.extend(sec(2, b"\x01\x00\x00\x00"));
    // sec 6 : 1 alias — sort=core/func, kind=0x01 (instance
    // core), instidx=0, nom "add".
    let mut a = vec![1, 0x00, 0x00, 0x01, 0x00];
    a.extend(name("add"));
    c.extend(sec(6, &a));
    // sec 11 : 1 export — nameattr 0x00 "add", sortidx core/func 0.
    let mut e = vec![1, 0x00];
    e.extend(name("add"));
    e.extend(b"\x00\x00\x00");
    c.extend(sec(11, &e));
    c
}

fn dir() -> std::path::PathBuf {
    let d = std::env::temp_dir().join(format!("juv_comp_{}", std::process::id()));
    std::fs::create_dir_all(&d).unwrap();
    d
}

#[test]
fn component_export_resolves_to_core_fn() {
    let p = dir().join("add_comp.wasm");
    std::fs::write(&p, add_comp()).unwrap();
    let i = |n: i64| RtValue::Int(n);
    let j = wasm::call(p.to_str().unwrap(), "add", &[i(20), i(22)], false)
        .unwrap();
    let juv_eval::json_parse::Json::Num(n) = j else {
        panic!("résultat non numérique : {j:?}");
    };
    assert_eq!(n, 42.0);
    // Export absent → erreur propre listant les exports vus.
    let e = wasm::call(p.to_str().unwrap(), "mul", &[], false)
        .unwrap_err();
    assert!(e.msg.contains("add"), "erreur liste exports : {e:?}");
}

#[test]
fn component_notes_and_errors() {
    // Composant tronqué → Err propre (pas de panic).
    let bad = dir().join("bad.wasm");
    std::fs::write(&bad, &HC[..6]).unwrap();
    assert!(wasm::call(bad.to_str().unwrap(), "x", &[], false).is_err());
    // Section canon (8) vue → notée, le reste parse quand même.
    let mut c = HC.to_vec();
    c.extend(sec(8, b"\x00")); // vec vide
    c.extend(sec(1, &add_wasm()));
    c.extend(sec(2, b"\x01\x00\x00\x00"));
    let mut a = vec![1, 0x00, 0x00, 0x01, 0x00];
    a.extend(name("add"));
    c.extend(sec(6, &a));
    let mut e = vec![1, 0x00];
    e.extend(name("add"));
    e.extend(b"\x00\x00\x00");
    c.extend(sec(11, &e));
    let p = dir().join("canon.wasm");
    std::fs::write(&p, c).unwrap();
    let i = |n: i64| RtValue::Int(n);
    let j = wasm::call(p.to_str().unwrap(), "add", &[i(1), i(2)], false)
        .unwrap();
    let juv_eval::json_parse::Json::Num(n) = j else {
        panic!("résultat non numérique : {j:?}");
    };
    assert_eq!(n, 3.0);
}
