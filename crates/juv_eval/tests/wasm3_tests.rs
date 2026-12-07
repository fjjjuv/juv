//! Host Wasm maison (T2) — elems passifs + ops de table :
//! `table.init` peuple la table à l'exécution, `table.set` +
//! `ref.func` écrivent une référence, `call_indirect` la suit.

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
/// `tab[1] = ref.func f0` via `table.set`, retourne `table.get 1`
/// (= 0). f2=disp(i,x) = `call_indirect` tab[i](x). Un seul
/// elem PASSIF [f0] — la table part vide tant que boot n'a pas
/// tourné.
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
    // après : tab[0] (init passif) et tab[1] (ref.func) = add10
    for idx in [0, 1] {
        let j = wasm::call(ps, "disp", &[i(idx), i(5)], false).unwrap();
        assert!(matches!(j, juv_eval::json_parse::Json::Num(n)
            if n == 15.0));
    }
}
