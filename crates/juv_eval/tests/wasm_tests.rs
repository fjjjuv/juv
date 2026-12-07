//! Host Wasm maison (T2) — `wasm::call` direct : fixtures .wasm
//! assemblées octet par octet (type/func/mem/export/code/data).
//! Couvre : i32 arith, récursion (call+if), mémoire+data, erreurs.

use juv_eval::wasm;
use juv_eval::Value;
use juv_rt::RtValue;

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
        .join(format!("juv_wasm_{}_{}", std::process::id(), tag));
    std::fs::create_dir_all(&d).unwrap();
    d
}

/// `(i32,i32)->i32` `add` : local.get 0, local.get 1, i32.add.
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

/// `(i32)->i32` `fib` récursif : n<2 ? n : fib(n-1)+fib(n-2).
fn fib_wasm() -> Vec<u8> {
    let mut m = H.to_vec();
    m.extend(sec(1, b"\x01\x60\x01\x7f\x01\x7f"));
    m.extend(sec(3, b"\x01\x00"));
    let mut e = vec![1];
    e.extend(name("fib"));
    e.extend(b"\x00\x00");
    m.extend(sec(7, &e));
    let body = b"\x00\x20\x00\x41\x02\x48\x04\x7f\x20\x00\x05\
        \x20\x00\x41\x01\x6b\x10\x00\x20\x00\x41\x02\x6b\x10\x00\x6a\x0b\x0b";
    let mut c = vec![1, body.len() as u8];
    c.extend(body);
    m.extend(sec(10, &c));
    m
}

/// `(i32)->i32` `ld` : mémoire 1 page, data `[01 02 03 04]`@0,
/// corps `i32.load(local0)`.
fn mem_wasm() -> Vec<u8> {
    let mut m = H.to_vec();
    m.extend(sec(1, b"\x01\x60\x01\x7f\x01\x7f"));
    m.extend(sec(3, b"\x01\x00"));
    m.extend(sec(5, b"\x01\x00\x01"));
    let mut e = vec![1];
    e.extend(name("ld"));
    e.extend(b"\x00\x00");
    m.extend(sec(7, &e));
    let body = b"\x00\x20\x00\x28\x02\x00\x0b";
    let mut c = vec![1, body.len() as u8];
    c.extend(body);
    m.extend(sec(10, &c));
    m.extend(sec(11, b"\x01\x00\x41\x00\x0b\x04\x01\x02\x03\x04"));
    m
}

fn call(path: &std::path::Path, f: &str, a: &[Value]) -> f64 {
    let j = wasm::call(path.to_str().unwrap(), f, a).unwrap();
    let juv_eval::json_parse::Json::Num(n) = j else {
        panic!("résultat non numérique : {j:?}");
    };
    n
}

#[test]
fn house_add_fib_mem() {
    let d = dir("ok");
    let (add, fib, mem) = (d.join("a.wasm"), d.join("f.wasm"), d.join("m.wasm"));
    std::fs::write(&add, add_wasm()).unwrap();
    std::fs::write(&fib, fib_wasm()).unwrap();
    std::fs::write(&mem, mem_wasm()).unwrap();
    let i = |n: i64| RtValue::Int(n);
    assert_eq!(call(&add, "add", &[i(20), i(22)]), 42.0);
    assert_eq!(call(&add, "add", &[i(-5), i(5)]), 0.0);
    assert_eq!(call(&fib, "fib", &[i(15)]), 610.0);
    assert_eq!(call(&mem, "ld", &[i(0)]), 67305985.0); // 0x04030201
    // export absent + fichier pourri → erreurs propres
    assert!(wasm::call(add.to_str().unwrap(), "nope", &[]).is_err());
    let bad = d.join("bad.wasm");
    std::fs::write(&bad, b"\0asm\x01\0\0\0\xff").unwrap();
    assert!(wasm::call(bad.to_str().unwrap(), "x", &[]).is_err());
    // arg non numérique / arité fausse → refus propre
    assert!(wasm::call(add.to_str().unwrap(), "add",
        &[RtValue::Str("s".into()), i(1)]).is_err());
    assert!(wasm::call(add.to_str().unwrap(), "add", &[i(1)]).is_err());
}

/// `_start` WASI-lite : import `wasi_snapshot_preview1.fd_write`
/// écrit "hello\n" via iovecs en mémoire linéaire.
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
    // sur stdout, retour Null — la chaîne d'import tient.
    let j = wasm::call(p.to_str().unwrap(), "_start", &[]).unwrap();
    assert!(matches!(j, juv_eval::json_parse::Json::Null));
}
