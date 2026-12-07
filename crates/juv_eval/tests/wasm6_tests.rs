//! Exceptions wasm (T2) — tag section (13), `try_table` (0x1f)
//! + `throw` (0x08) : patron Emscripten C++ try/catch.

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

/// tryit(flag) : try_table (result i32) catch tag0→l0 —
/// flag→`throw 0`(charge 42) ; sinon 1. fails() : `throw 0` nu.
/// tag 0 = `(i32)->()` (type 1).
fn exn_wasm() -> Vec<u8> {
    let mut m = H.to_vec();
    m.extend(sec(1, b"\x02\x60\x01\x7f\x01\x7f\x60\x01\x7f\x00"));
    m.extend(sec(3, b"\x02\x00\x00"));
    let mut e = vec![2];
    for (nm, fx) in [("tryit", 0u8), ("fails", 1)] {
        e.extend(name(nm));
        e.extend([0, fx]);
    }
    m.extend(sec(7, &e));
    m.extend(sec(13, b"\x01\x00\x01"));
    m.extend(sec(10, b"\x02\
        \x14\x00\x1f\x7f\x01\x00\x00\x00\x20\x00\x04\x40\
        \x41\x2a\x08\x00\x0b\x41\x01\x0b\x0b\
        \x06\x00\x41\x07\x08\x00\x0b"));
    m
}

#[test]
fn try_table_throw() {
    let d = std::env::temp_dir()
        .join(format!("juv_wasm6_{}", std::process::id()));
    std::fs::create_dir_all(&d).unwrap();
    let p = d.join("x.wasm");
    std::fs::write(&p, exn_wasm()).unwrap();
    let ps = p.to_str().unwrap();
    // flag 1 → throw(42) rattrapé par catch tag0 ; flag 0 → 1
    for (flag, want) in [(1, 42.0), (0, 1.0)] {
        let j = wasm::call(ps, "tryit", &[Value::Int(flag)],
            false).unwrap();
        assert!(matches!(j, juv_eval::json_parse::Json::Num(n)
            if n == want), "flag {flag}");
    }
    // `throw` sans try → erreur propre « non rattrapée »
    let e = wasm::call(ps, "fails", &[Value::Int(0)], false)
        .unwrap_err();
    assert!(format!("{e:?}").contains("non rattrapée"), "{e:?}");
}
