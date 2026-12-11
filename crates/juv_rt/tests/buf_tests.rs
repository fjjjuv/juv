//! Buffers TMAD v0 (M5) : round-trip, format octet par octet,
//! rejets propres, stress volumineux.

use juv_rt::{call_builtin, RtValue};

fn dir(tag: &str) -> std::path::PathBuf {
    let d = std::env::temp_dir()
        .join(format!("juv_tmad_{}_{}", std::process::id(), tag));
    std::fs::create_dir_all(&d).unwrap();
    d
}

fn s(p: &std::path::Path) -> RtValue {
    RtValue::Str(p.to_string_lossy().into_owned())
}

fn write(p: &std::path::Path, items: Vec<RtValue>) {
    call_builtin("buf_write", &[s(p), RtValue::list(items)]).unwrap();
}

fn read(p: &std::path::Path) -> Vec<RtValue> {
    match call_builtin("buf_read", &[s(p)]).unwrap() {
        RtValue::List(l) => l.lock().unwrap().clone(),
        _ => panic!("buf_read doit rendre une list"),
    }
}

/// Round-trip int + info + layout exact des 16 premiers octets.
#[test]
fn int_roundtrip_and_layout() {
    let d = dir("a");
    let f = d.join("v.tmad");
    write(&f, vec![RtValue::Int(10), RtValue::Int(-2), RtValue::Int(300)]);
    let b = std::fs::read(&f).unwrap();
    assert_eq!(&b[..8], b"TMAD1\x01\x01\x00");
    assert_eq!(&b[8..16], &3u64.to_le_bytes());
    assert_eq!(&b[16..24], &10i64.to_le_bytes());
    assert_eq!(&b[24..32], &(-2i64).to_le_bytes());
    let v = read(&f);
    assert_eq!(
        v.iter().map(|x| match x { RtValue::Int(i) => *i, _ => 0 }).collect::<Vec<_>>(),
        vec![10, -2, 300]
    );
    match call_builtin("buf_info", &[s(&f)]).unwrap() {
        RtValue::Str(t) => assert_eq!(t, "TMAD1 i64[3]"),
        _ => panic!("buf_info doit rendre str"),
    }
    std::fs::remove_dir_all(&d).ok();
}

/// Float + liste vide + hétérogène refusée + mauvais arg.
#[test]
fn float_empty_hetero_errors() {
    let d = dir("b");
    let f = d.join("w.tmad");
    write(&f, vec![RtValue::Float(1.5), RtValue::Float(-0.25)]);
    let v = read(&f);
    assert_eq!(
        v.iter().map(|x| match x { RtValue::Float(x) => *x, _ => 0.0 }).collect::<Vec<_>>(),
        vec![1.5, -0.25]
    );
    match call_builtin("buf_info", &[s(&f)]).unwrap() {
        RtValue::Str(t) => assert_eq!(t, "TMAD1 f64[2]"),
        _ => panic!(),
    }
    write(&f, vec![]); // vide : dtype i64, 0 élément
    assert_eq!(read(&f).len(), 0);
    let e = call_builtin(
        "buf_write",
        &[s(&f), RtValue::list(vec![RtValue::Int(1), RtValue::Float(2.0)])],
    );
    assert!(e.unwrap_err().contains("heterogeneous"));
    let e = call_builtin("buf_write", &[s(&f), RtValue::Str("x".into())]);
    assert!(e.unwrap_err().contains("list"));
    std::fs::remove_dir_all(&d).ok();
}

/// Rejets : magic absent, dtype inconnu, données tronquées.
#[test]
fn corrupt_buffers_rejected() {
    let d = dir("c");
    let f = d.join("x.tmad");
    std::fs::write(&f, b"pas tmad du tout").unwrap();
    assert!(call_builtin("buf_read", &[s(&f)]).is_err());
    let mut b = b"TMAD1\x09\x01\x00".to_vec(); // dtype 9 inconnu
    b.extend_from_slice(&1u64.to_le_bytes());
    b.extend_from_slice(&0i64.to_le_bytes());
    std::fs::write(&f, &b).unwrap();
    assert!(call_builtin("buf_read", &[s(&f)]).unwrap_err().contains("dtype"));
    let mut b = b"TMAD1\x01\x01\x00".to_vec(); // dit 1 élément, 0 donné
    b.extend_from_slice(&1u64.to_le_bytes());
    std::fs::write(&f, &b).unwrap();
    assert!(call_builtin("buf_read", &[s(&f)]).unwrap_err().contains("truncated"));
    std::fs::remove_dir_all(&d).ok();
}

/// Stress : 200k éléments int, round-trip exact + valeurs vérifiées
/// en plusieurs positions (pas seulement la taille).
#[test]
fn stress_large_buffer() {
    let d = dir("d");
    let f = d.join("big.tmad");
    let n = 200_000i64;
    let items: Vec<RtValue> = (0..n).map(|i| RtValue::Int(i * 7 - 3)).collect();
    write(&f, items);
    let raw = std::fs::read(&f).unwrap();
    assert_eq!(raw.len() as u64, 16 + 8 * n as u64);
    let v = read(&f);
    assert_eq!(v.len() as i64, n);
    for &i in &[0i64, 1, 999, n / 2, n - 1] {
        match &v[i as usize] {
            RtValue::Int(x) => assert_eq!(*x, i * 7 - 3),
            _ => panic!(),
        }
    }
    std::fs::remove_dir_all(&d).ok();
}
