//! WASI-lite v2 (T2) — `clock_time_get`, `random_get`,
//! `environ_sizes_get`, `fd_seek` sur un module multi-imports ;
//! memory effects reread via the `ld(p)->i32` export.

use juv_eval::wasm;
use juv_eval::Value;

const H: &[u8] = b"\0asm\x01\0\0\0";

/// taille de section en LEB128 (les sections >127 octets
/// tiennent sur 2 octets).
fn sec(id: u8, pay: &[u8]) -> Vec<u8> {
    let (mut v, mut n) = (vec![id], pay.len());
    loop {
        v.push((n & 0x7f) as u8 | if n > 0x7f { 0x80 } else { 0 });
        n >>= 7;
        if n == 0 {
            break;
        }
    }
    v.extend_from_slice(pay);
    v
}
fn name(s: &str) -> Vec<u8> {
    let mut v = vec![s.len() as u8];
    v.extend_from_slice(s.as_bytes());
    v
}

/// 4 imports wasi (fidx 0-3) + 5 locales (4-8) : clk/rnd/env/
/// seek `()->i32` + `ld(p)->i32` rereads the written memory.
fn wasi_wasm() -> Vec<u8> {
    let mut m = H.to_vec();
    m.extend(sec(1, b"\x05\
        \x60\x00\x01\x7f\
        \x60\x03\x7f\x7e\x7f\x01\x7f\
        \x60\x02\x7f\x7f\x01\x7f\
        \x60\x04\x7f\x7e\x7f\x7f\x01\x7f\
        \x60\x01\x7f\x01\x7f"));
    let mut im = vec![4];
    for (nm, ty) in [("clock_time_get", 1u8), ("random_get", 2),
        ("environ_sizes_get", 2), ("fd_seek", 3)] {
        im.extend(name("wasi_snapshot_preview1"));
        im.extend(name(nm));
        im.extend([0, ty]);
    }
    m.extend(sec(2, &im));
    m.extend(sec(3, b"\x05\x00\x00\x00\x00\x04"));
    m.extend(sec(5, b"\x01\x00\x01"));
    let mut e = vec![5];
    for (nm, fx) in [("clk", 4u8), ("rnd", 5), ("env", 6),
        ("seek", 7), ("ld", 8)] {
        e.extend(name(nm));
        e.extend([0, fx]);
    }
    m.extend(sec(7, &e));
    m.extend(sec(10, b"\x05\
        \x0a\x00\x41\x00\x42\x00\x41\x10\x10\x00\x0b\
        \x08\x00\x41\x20\x41\x08\x10\x01\x0b\
        \x0a\x00\x41\xc0\x00\x41\xc4\x00\x10\x02\x0b\
        \x0d\x00\x41\x01\x42\x00\x41\x00\x41\xd0\x00\x10\x03\x0b\
        \x07\x00\x20\x00\x28\x02\x00\x0b"));
    m
}

fn call(p: &str, f: &str, a: &[Value]) -> f64 {
    let juv_eval::json_parse::Json::Num(n) =
        wasm::call(p, f, a, false).unwrap()
    else { panic!("{f}") };
    n
}

#[test]
fn wasi_lite2() {
    let d = std::env::temp_dir()
        .join(format!("juv_wasm5_{}", std::process::id()));
    std::fs::create_dir_all(&d).unwrap();
    let p = d.join("w.wasm");
    std::fs::write(&p, wasi_wasm()).unwrap();
    let ps = p.to_str().unwrap();
    let ld = |o| call(ps, "ld", &[Value::Int(o)]);
    // clock_time_get: errno 0 + UNIX ns at 16 (> 1.7e18)
    assert_eq!(call(ps, "clk", &[]), 0.0);
    assert!(ld(16) != 0.0 && ld(20) != 0.0);
    // random_get: errno 0 + 8 bytes at 32 not all zero
    assert_eq!(call(ps, "rnd", &[]), 0.0);
    assert!(ld(32) != 0.0 || ld(36) != 0.0);
    // environ_sizes_get: errno 0 + 0,0 at 64/68
    assert_eq!(call(ps, "env", &[]), 0.0);
    assert!(ld(64) == 0.0 && ld(68) == 0.0);
    // fd_seek sur stdout → ESPIPE (29)
    assert_eq!(call(ps, "seek", &[]), 29.0);
}

/// Post-MVP LLVM : sign-extension (0xc0-c4), `trunc_sat` (0xfc
/// 0-7), `return_call`/`_indirect` (0x12/0x13).
/// fns : 0=sext, 1=sext64, 2=sat, 3=f(→7), 4=g(return_call f),
/// 5=gind(return_call_indirect tab[0]=f), 6=sel, 7=selt,
/// 8=tcopy (tab[1]→tab[0]), 9=disp(call_indirect tab[0]),
/// 10=h(→9). Table min2 = [f, h].
fn post_wasm() -> Vec<u8> {
    let mut m = H.to_vec();
    m.extend(sec(1, b"\x03\x60\x00\x01\x7f\x60\x00\x01\x7e\
        \x60\x03\x7f\x7f\x7f\x01\x7f"));
    m.extend(sec(3,
        b"\x0b\x00\x01\x00\x00\x00\x00\x02\x02\x00\x00\x00"));
    m.extend(sec(4, b"\x01\x70\x00\x02"));
    let mut e = vec![8];
    for (nm, fx) in [("sext", 0u8), ("sext64", 1), ("sat", 2),
        ("g", 4), ("gind", 5), ("sel", 6), ("tcopy", 8),
        ("disp", 9)] {
        e.extend(name(nm));
        e.extend([0, fx]);
    }
    m.extend(sec(7, &e));
    m.extend(sec(9, b"\x01\x00\x41\x00\x0b\x02\x03\x0a"));
    m.extend(sec(10, b"\x0b\
        \x07\x00\x41\xff\xff\x03\xc1\x0b\
        \x06\x00\x42\xff\x03\xc2\x0b\
        \x0d\x00\x44\xea\x8c\xa0\x39\x59\x3e\x29\x46\xfc\x02\x0b\
        \x04\x00\x41\x07\x0b\
        \x04\x00\x12\x03\x0b\
        \x07\x00\x41\x00\x13\x00\x00\x0b\
        \x09\x00\x20\x00\x20\x01\x20\x02\x1b\x0b\
        \x0b\x00\x20\x00\x20\x01\x20\x02\x1c\x01\x7f\x0b\
        \x0e\x00\x41\x00\x41\x01\x41\x01\xfc\x0e\x00\x00\x41\x00\x0b\
        \x07\x00\x41\x00\x11\x00\x00\x0b\
        \x04\x00\x41\x09\x0b"));
    m
}

#[test]
fn post_mvp_ops() {
    let d = std::env::temp_dir()
        .join(format!("juv_wasm5_{}", std::process::id()));
    std::fs::create_dir_all(&d).unwrap();
    let p = d.join("p.wasm");
    std::fs::write(&p, post_wasm()).unwrap();
    let ps = p.to_str().unwrap();
    // i32.extend16_s(0xFFFF) → -1 ; i64.extend8_s(255) → -1
    assert_eq!(call(ps, "sext", &[]), -1.0);
    assert_eq!(call(ps, "sext64", &[]), -1.0);
    // i32.trunc_sat_f64_s(1e30) → sature i32::MAX
    assert_eq!(call(ps, "sat", &[]), 2147483647.0);
    // return_call + return_call_indirect → 7
    assert_eq!(call(ps, "g", &[]), 7.0);
    assert_eq!(call(ps, "gind", &[]), 7.0);
    // select(v1,v2,c) : c≠0 → v1
    let sel = |x, y, c| call(ps, "sel", &[Value::Int(x),
        Value::Int(y), Value::Int(c)]);
    assert_eq!(sel(1, 2, 1), 1.0);
    assert_eq!(sel(1, 2, 0), 2.0);
    // table.copy tab[1]=h → tab[0] ; disp() = 9 au lieu de 7
    assert_eq!(call(ps, "disp", &[]), 7.0);
    assert_eq!(call(ps, "tcopy", &[]), 0.0);
    assert_eq!(call(ps, "disp", &[]), 9.0);
}
