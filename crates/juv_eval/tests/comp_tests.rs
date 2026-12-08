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
    // Section canon (8) vide → notée, le reste parse quand même.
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

/// Module `run` : importe `env.imp` (i32,i32)->i32, exporte
/// `run` ()->i32 appelant `imp(3,4)` — pour le test `with`.
fn run_wasm() -> Vec<u8> {
    let mut m = H.to_vec();
    // types : (i32,i32)->i32 et ()->i32
    m.extend(sec(1, b"\x02\x60\x02\x7f\x7f\x01\x7f\x60\x00\x01\x7f"));
    // import : env.add func type0
    let mut i = vec![1];
    i.extend(name("env"));
    i.extend(name("add"));
    i.extend(b"\x00\x00");
    m.extend(sec(2, &i));
    m.extend(sec(3, b"\x01\x01")); // 1 fn type1
    let mut e = vec![1];
    e.extend(name("run"));
    e.extend(b"\x00\x01");
    m.extend(sec(7, &e));
    // body : i32.const 3, i32.const 4, call 0, end
    let body = b"\x00\x41\x03\x41\x04\x10\x00\x0b";
    let mut c = vec![1, body.len() as u8];
    c.extend(body);
    m.extend(sec(10, &c));
    m
}

/// `with` : inst M (import env) liée à inst E — `run()`→7.
#[test]
fn component_with_links_instances() {
    let mut c = HC.to_vec();
    c.extend(sec(1, &add_wasm())); // module 0 = E
    c.extend(sec(1, &run_wasm())); // module 1 = M
    // sec 2 : inst E sans args ; inst M with ("env" instance 0).
    let mut i = vec![2, 0x00, 0x00, 0x00, 0x00, 0x01, 0x01];
    i.extend(name("env"));
    i.extend(b"\x12\x00"); // 0x12 = instance, idx 0
    c.extend(sec(2, &i));
    // alias core export inst1 "run" (func) → core_funcs[0].
    let mut a = vec![1, 0x00, 0x00, 0x01, 0x01];
    a.extend(name("run"));
    c.extend(sec(6, &a));
    let mut e = vec![1, 0x00];
    e.extend(name("run"));
    e.extend(b"\x00\x00\x00");
    c.extend(sec(11, &e));
    let p = dir().join("with.wasm");
    std::fs::write(&p, c).unwrap();
    let j = wasm::call(p.to_str().unwrap(), "run", &[], false).unwrap();
    let juv_eval::json_parse::Json::Num(n) = j else {
        panic!("résultat non numérique : {j:?}");
    };
    assert_eq!(n, 7.0);
}

/// Module `strlen` : mémoire + realloc + `strlen(ptr,len)->len`.
fn str_wasm() -> Vec<u8> {
    let mut m = H.to_vec();
    // types : (i32,i32)->i32 et (i32,i32,i32,i32)->i32
    m.extend(sec(1, b"\x02\x60\x02\x7f\x7f\x01\x7f\x60\x04\x7f\x7f\x7f\x7f\x01\x7f"));
    m.extend(sec(3, b"\x02\x00\x01")); // fns type 0,1
    m.extend(sec(5, b"\x01\x00\x01")); // mem min 1
    let mut e = vec![3];
    e.extend(name("strlen"));
    e.extend(b"\x00\x00");
    e.extend(name("memory"));
    e.extend(b"\x02\x00"); // kind 2 mem idx 0
    e.extend(name("realloc"));
    e.extend(b"\x00\x01");
    m.extend(sec(7, &e));
    // strlen : local.get 1 ; realloc : i32.const 128
    let b1 = b"\x00\x20\x01\x0b";
    let b2 = b"\x00\x41\x80\x01\x0b";
    let mut c = vec![2, b1.len() as u8];
    c.extend(b1);
    c.push(b2.len() as u8);
    c.extend(b2);
    m.extend(sec(10, &c));
    m
}

/// `canon lift` + ABI : `strlen(string)->s32` — utf8 via
/// `realloc`+`memory` — « hé » (3 octets utf8) → 3.
#[test]
fn component_canon_lift_string() {
    let mut c = HC.to_vec();
    c.extend(sec(1, &str_wasm()));
    c.extend(sec(2, b"\x01\x00\x00\x00"));
    // aliases : strlen → core_funcs[0], realloc → [1].
    for n in ["strlen", "realloc"] {
        let mut a = vec![1, 0x00, 0x00, 0x01, 0x00];
        a.extend(name(n));
        c.extend(sec(6, &a));
    }
    // sec 7 : functype (param "s" string) -> s32.
    c.extend(sec(7, b"\x01\x40\x01\x01\x73\x73\x00\x7a"));
    // sec 8 : lift cf0, opts(memory 0, realloc 1), typeidx 0.
    c.extend(sec(8, b"\x01\x00\x00\x00\x02\x03\x00\x04\x01\x00"));
    // export "strlen" sortidx func 0 + externtype func t0.
    let mut e = vec![1, 0x00];
    e.extend(name("strlen"));
    e.extend(b"\x01\x00\x01\x00");
    c.extend(sec(11, &e));
    let p = dir().join("lift.wasm");
    std::fs::write(&p, c).unwrap();
    let j = wasm::call(p.to_str().unwrap(), "strlen", &[RtValue::Str("hé".into())], false)
        .unwrap();
    let juv_eval::json_parse::Json::Num(n) = j else {
        panic!("résultat non numérique : {j:?}");
    };
    assert_eq!(n, 3.0);
}

/// `canon lift` scalaire : `add(s32,s32)->s32` exporté en `func`.
#[test]
fn component_canon_lift_scalars() {
    let mut c = HC.to_vec();
    c.extend(sec(1, &add_wasm()));
    c.extend(sec(2, b"\x01\x00\x00\x00"));
    let mut a = vec![1, 0x00, 0x00, 0x01, 0x00];
    a.extend(name("add"));
    c.extend(sec(6, &a));
    // functype (param x s32)(param y s32) -> s32
    c.extend(sec(7, b"\x01\x40\x02\x01\x78\x7a\x01\x79\x7a\x00\x7a"));
    // lift cf0, 0 opts, typeidx 0.
    c.extend(sec(8, b"\x01\x00\x00\x00\x00\x00"));
    let mut e = vec![1, 0x00];
    e.extend(name("add"));
    e.extend(b"\x01\x00\x01\x00");
    c.extend(sec(11, &e));
    let p = dir().join("lift_s.wasm");
    std::fs::write(&p, c).unwrap();
    let i = |n: i64| RtValue::Int(n);
    let j = wasm::call(p.to_str().unwrap(), "add", &[i(2), i(40)], false)
        .unwrap();
    let juv_eval::json_parse::Json::Num(n) = j else {
        panic!("résultat non numérique : {j:?}");
    };
    assert_eq!(n, 42.0);
}

/// Composant imbriqué (sec 4) instancié (sec 5) — export `add`
/// du composant interne ressort par alias sort=core func.
#[test]
fn component_nested_instantiated() {
    let mut c = HC.to_vec();
    c.extend(sec(4, &add_comp())); // composant imbriqué entier
    c.extend(sec(5, b"\x01\x00\x00\x00")); // instantiate comp0
    // alias EXPORT d'instance composant : sort 0x00/0x00, kind 0x00,
    // instidx 0, nom "add" → core_funcs[0].
    let mut a = vec![1, 0x00, 0x00, 0x00, 0x00];
    a.extend(name("add"));
    c.extend(sec(6, &a));
    let mut e = vec![1, 0x00];
    e.extend(name("add"));
    e.extend(b"\x00\x00\x00");
    c.extend(sec(11, &e));
    let p = dir().join("nested.wasm");
    std::fs::write(&p, c).unwrap();
    let i = |n: i64| RtValue::Int(n);
    let j = wasm::call(p.to_str().unwrap(), "add", &[i(1), i(41)], false)
        .unwrap();
    let juv_eval::json_parse::Json::Num(n) = j else {
        panic!("résultat non numérique : {j:?}");
    };
    assert_eq!(n, 42.0);
}
