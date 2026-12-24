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
    // i18n'd messages — pin English regardless of user config.
    std::env::set_var("JUV_LANG", "en");
    let d = std::env::temp_dir()
        .join(format!("juv_wasm6_{}", std::process::id()));
    std::fs::create_dir_all(&d).unwrap();
    let p = d.join("x.wasm");
    std::fs::write(&p, exn_wasm()).unwrap();
    let ps = p.to_str().unwrap();
    // flag 1 → throw(42) caught by catch tag0; flag 0 → 1
    for (flag, want) in [(1, 42.0), (0, 1.0)] {
        let j = wasm::call(ps, "tryit", &[Value::Int(flag)],
            false).unwrap();
        assert!(matches!(j, juv_eval::json_parse::Json::Num(n)
            if n == want), "flag {flag}");
    }
    // `throw` without try → clean "uncaught" error
    let e = wasm::call(ps, "fails", &[Value::Int(0)], false)
        .unwrap_err();
    assert!(format!("{e:?}").contains("uncaught"), "{e:?}");
}

/// Two memories: mem0 "WXYZ"@0 (data flag 0), mem1 "ABCD"@0
/// (data flag 2 + memidx). ld1 loads via memarg bit6+memidx,
/// mv = `memory.copy 1 0`, sz1 = `memory.size 1`.
fn mm_wasm() -> Vec<u8> {
    let mut m = H.to_vec();
    m.extend(sec(1, b"\x02\x60\x01\x7f\x01\x7f\x60\x00\x01\x7f"));
    m.extend(sec(3, b"\x04\x00\x00\x01\x01"));
    m.extend(sec(5, b"\x02\x00\x01\x00\x01"));
    let mut e = vec![4];
    for (nm, fx) in [("ld0", 0u8), ("ld1", 1), ("sz1", 2),
        ("mv", 3)]
    {
        e.extend(name(nm));
        e.extend([0, fx]);
    }
    m.extend(sec(7, &e));
    m.extend(sec(10, b"\x04\
        \x07\x00\x20\x00\x28\x00\x00\x0b\
        \x08\x00\x20\x00\x28\x40\x01\x00\x0b\
        \x04\x00\x3f\x01\x0b\
        \x0e\x00\x41\x08\x41\x00\x41\x04\xfc\x0a\x01\x00\
        \x41\x00\x0b"));
    let mut d = vec![2];
    d.extend(b"\x00\x41\x00\x0b\x04WXYZ");
    d.extend(b"\x02\x01\x41\x00\x0b\x04ABCD");
    m.extend(sec(11, &d));
    m
}

#[test]
fn multi_memory() {
    std::env::set_var("JUV_LANG", "en");
    let d = std::env::temp_dir()
        .join(format!("juv_wasm6m_{}", std::process::id()));
    std::fs::create_dir_all(&d).unwrap();
    let p = d.join("mm.wasm");
    std::fs::write(&p, mm_wasm()).unwrap();
    let ps = p.to_str().unwrap();
    let num = |f: &str, a: &[Value]| match wasm::call(ps, f, a, false)
        .unwrap()
    {
        juv_eval::json_parse::Json::Num(n) => n,
        j => panic!("{f} → {j:?}"),
    };
    assert_eq!(num("ld0", &[Value::Int(0)]), 1515804759.0); // WXYZ
    assert_eq!(num("ld1", &[Value::Int(0)]), 1145258561.0); // ABCD
    assert_eq!(num("sz1", &[]), 1.0);
    assert_eq!(num("mv", &[]), 0.0);
    // mem1[8..12] = copie de mem0[0..4] → "WXYZ"
    assert_eq!(num("ld1", &[Value::Int(8)]), 1515804759.0);
}
