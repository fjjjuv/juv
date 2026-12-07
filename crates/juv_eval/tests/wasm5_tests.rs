//! WASI-lite v2 (T2) — `clock_time_get`, `random_get`,
//! `environ_sizes_get`, `fd_seek` sur un module multi-imports ;
//! effets mémoire relus via l'export `ld(p)->i32`.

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
/// seek `()->i32` + `ld(p)->i32` relit la mémoire écrite.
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
    // clock_time_get : errno 0 + ns UNIX à 16 (> 1.7e18)
    assert_eq!(call(ps, "clk", &[]), 0.0);
    assert!(ld(16) != 0.0 && ld(20) != 0.0);
    // random_get : errno 0 + 8 octets à 32 non tous nuls
    assert_eq!(call(ps, "rnd", &[]), 0.0);
    assert!(ld(32) != 0.0 || ld(36) != 0.0);
    // environ_sizes_get : errno 0 + 0,0 à 64/68
    assert_eq!(call(ps, "env", &[]), 0.0);
    assert!(ld(64) == 0.0 && ld(68) == 0.0);
    // fd_seek sur stdout → ESPIPE (29)
    assert_eq!(call(ps, "seek", &[]), 29.0);
}
