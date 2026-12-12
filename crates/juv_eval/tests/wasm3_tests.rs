//! Host Wasm maison (T2) — elems passifs + ops de table :
//! `table.init` populates the table at run time, `table.set` +
//! `ref.func` write a reference, `call_indirect` follows it.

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
fn i(n: i64) -> Value {
    Value::Int(n)
}

/// f0=add10, f1=boot : `table.init seg0` en tab[0] puis
/// `tab[1] = ref.func f0` via `table.set`, returns `table.get 1`
/// (= 0). f2=disp(i,x) = `call_indirect` tab[i](x). Un seul
/// elem PASSIF [f0] — la table part vide tant que boot n'a pas
/// ran.
fn ptab_wasm() -> Vec<u8> {
    let mut m = H.to_vec();
    m.extend(sec(1,
        b"\x03\x60\x01\x7f\x01\x7f\x60\x00\x01\x7f\x60\x02\x7f\x7f\x01\x7f"));
    m.extend(sec(3, b"\x03\x00\x01\x02"));
    m.extend(sec(4, b"\x01\x70\x00\x02"));
    let mut e = vec![2];
    e.extend(name("boot"));
    e.extend(b"\x00\x01");
    e.extend(name("disp"));
    e.extend(b"\x00\x02");
    m.extend(sec(7, &e));
    m.extend(sec(9, b"\x01\x01\x00\x01\x00"));
    m.extend(sec(10, b"\x03\
        \x07\x00\x20\x00\x41\x0a\x6a\x0b\
        \x14\x00\x41\x00\x41\x00\x41\x01\xfc\x0c\x00\x00\
        \x41\x01\xd2\x00\x26\x41\x01\x25\x0b\
        \x09\x00\x20\x01\x20\x00\x11\x00\x00\x0b"));
    m
}

/// f0=prep : `memory.init seg0 "XYZ"` en [16], `memory.copy`
/// [16..19]→[24], `memory.fill` [30..33]='*', retourne
/// `i32.load8_u 24` (= 'X' = 88). f1=drop : `data.drop 0`.
fn bulk_wasm() -> Vec<u8> {
    let mut m = H.to_vec();
    m.extend(sec(1, b"\x01\x60\x00\x01\x7f"));
    m.extend(sec(3, b"\x02\x00\x00"));
    m.extend(sec(5, b"\x01\x00\x01"));
    let mut e = vec![2];
    e.extend(name("prep"));
    e.extend(b"\x00\x00");
    e.extend(name("drop"));
    e.extend(b"\x00\x01");
    m.extend(sec(7, &e));
    m.extend(sec(10, b"\x02\
        \x24\x00\x41\x10\x41\x00\x41\x03\xfc\x08\x00\x00\
        \x41\x18\x41\x10\x41\x03\xfc\x0a\x00\x00\
        \x41\x1e\x41\x2a\x41\x03\xfc\x0b\x00\
        \x41\x18\x2d\x00\x00\x0b\
        \x07\x00\xfc\x09\x00\x41\x00\x0b"));
    m.extend(sec(11, b"\x01\x01\x03XYZ"));
    m
}

#[test]
fn bulk_memory_ops() {
    let d = std::env::temp_dir()
        .join(format!("juv_wasm3b_{}", std::process::id()));
    std::fs::create_dir_all(&d).unwrap();
    let p = d.join("b.wasm");
    std::fs::write(&p, bulk_wasm()).unwrap();
    let ps = p.to_str().unwrap();
    // init passif + copy [16]→[24] : load8_u(24) = 'X' = 88
    let j = wasm::call(ps, "prep", &[], false).unwrap();
    assert!(matches!(j, juv_eval::json_parse::Json::Num(n) if n == 88.0));
    // data.drop 0 → retried memory.init = clean error
    wasm::call(ps, "drop", &[], false).unwrap();
    assert!(wasm::call(ps, "prep", &[], false).is_err());
}

#[test]
fn passive_elem_table_init() {
    let d = std::env::temp_dir()
        .join(format!("juv_wasm3_{}", std::process::id()));
    std::fs::create_dir_all(&d).unwrap();
    let p = d.join("p.wasm");
    std::fs::write(&p, ptab_wasm()).unwrap();
    let ps = p.to_str().unwrap();
    // avant `boot` : table vide → call_indirect nul
    assert!(wasm::call(ps, "disp", &[i(0), i(5)], false).is_err());
    // boot : table.init + table.set(ref.func) → table.get 1 = 0
    let j = wasm::call(ps, "boot", &[], false).unwrap();
    assert!(matches!(j, juv_eval::json_parse::Json::Num(n) if n == 0.0));
    // after: tab[0] (passive init) and tab[1] (ref.func) = add10
    for idx in [0, 1] {
        let j = wasm::call(ps, "disp", &[i(idx), i(5)], false).unwrap();
        assert!(matches!(j, juv_eval::json_parse::Json::Num(n)
            if n == 15.0));
    }
}

/// Module qui IMPORTE sa table (`env.__indirect_function_table`,
/// Emscripten pattern): the host allocates, the active elem fills it,
/// `call_indirect` dispatch. fns : 0=add10, 1=mul2, 2=disp(x,i).
#[test]
fn imported_table() {
    let mut m = b"\x00asm\x01\x00\x00\x00".to_vec();
    m.extend(sec(1, b"\x02\x60\x01\x7f\x01\x7f\x60\x02\x7f\x7f\x01\x7f"));
    let mut im = name("env");
    im.extend(name("__indirect_function_table"));
    im.extend(b"\x01\x70\x00\x02");
    m.extend(sec(2, &{
        let mut v = vec![1]; v.extend(im); v
    }));
    m.extend(sec(3, b"\x03\x00\x00\x01"));
    m.extend(sec(9, b"\x01\x00\x41\x00\x0b\x02\x00\x01"));
    let mut e = name("disp");
    e.extend(b"\x00\x02");
    m.extend(sec(7, &{ let mut v = vec![1]; v.extend(e); v }));
    m.extend(sec(10, b"\x03\
        \x07\x00\x20\x00\x41\x0a\x6a\x0b\
        \x07\x00\x20\x00\x41\x02\x6c\x0b\
        \x09\x00\x20\x00\x20\x01\x11\x00\x00\x0b"));
    let d = std::env::temp_dir()
        .join(format!("juv_wasm3_{}", std::process::id()));
    std::fs::create_dir_all(&d).unwrap();
    let p = d.join("it.wasm");
    std::fs::write(&p, m).unwrap();
    let ps = p.to_str().unwrap();
    let j = wasm::call(ps, "disp", &[i(5), i(0)], false).unwrap();
    assert!(matches!(j, juv_eval::json_parse::Json::Num(n)
        if n == 15.0));
    let j = wasm::call(ps, "disp", &[i(5), i(1)], false).unwrap();
    assert!(matches!(j, juv_eval::json_parse::Json::Num(n)
        if n == 10.0));
}
