//! E2E pont Node.js (M7) : `foreign "node:mod": f(args) -> ty`
//! calls `node -e` (require, JSON stdin/stdout). Skipped without node.

use std::process::Command;

fn juv() -> &'static str {
    env!("CARGO_BIN_EXE_juv")
}

fn have_node() -> bool {
    Command::new("node")
        .arg("--version")
        .output()
        .map(|o| o.status.success())
        .unwrap_or(false)
}

fn run_src(tag: &str, src: &str) -> (String, String) {
    let dir = std::env::temp_dir().join(format!("juvjs{}{}", std::process::id(), tag));
    std::fs::create_dir_all(&dir).unwrap();
    let f = dir.join("t.juv");
    std::fs::write(&f, src).unwrap();
    let o = Command::new(juv())
        .arg("run")
        .arg(&f)
        .output()
        .unwrap();
    (
        String::from_utf8_lossy(&o.stdout).into_owned(),
        String::from_utf8_lossy(&o.stderr).into_owned(),
    )
}

/// Modules natifs node (`node:crypto` → `require("node:crypto")`).
#[test]
fn js_native_module() {
    if !have_node() {
        return;
    }
    let (out, err) = run_src(
        "a",
        "foreign \"node:node:crypto\": randomInt(n) -> int\n\
         foreign \"node:node:util\": stripVTControlCharacters(s) -> str\n\
         print(randomInt(100) >= 0)\n\
         print(stripVTControlCharacters(\"\u{1b}[31mx\u{1b}[0m\"))\n",
    );
    assert!(err.is_empty(), "stderr: {err}");
    let ls: Vec<&str> = out.lines().collect();
    assert_eq!(ls, ["true", "x"]);
}

/// Clean errors: missing module, arity, injection.
#[test]
fn js_clean_errors() {
    if !have_node() {
        return;
    }
    let (_, e) = run_src(
        "b",
        "foreign \"node:node:no_mod_xyz\": f(a) -> int\nf(1)\n",
    );
    assert!(e.contains("foreign node"), "stderr: {e}");
    let (_, e) = run_src(
        "b",
        "foreign \"node:x;rm\": f(a) -> int\n",
    );
    assert!(e.contains("invalid name"), "stderr: {e}");
}

/// e2e imports Juv→wasm : `wasm_imp` enregistre une fonction Juv
/// that the wasm module calls as an import (homegrown host, no node).
#[test]
fn wasm_juv_import() {
    let dir = std::env::temp_dir().join(format!("juvwi{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let w = dir.join("imp.wasm");
    // ty (i32)->i32 ; import env.cb (fidx 0) ; export run(x)=cb(x)
    let mut m = b"\x00asm\x01\x00\x00\x00".to_vec();
    let mut sec = |id: u8, p: &[u8]| {
        m.push(id); m.push(p.len() as u8); m.extend_from_slice(p);
    };
    let nm = |s: &str| {
        let mut v = vec![s.len() as u8]; v.extend(s.as_bytes()); v
    };
    sec(1, &[0x01, 0x60, 0x01, 0x7f, 0x01, 0x7f]);
    let mut i = vec![0x01];
    i.extend(nm("env")); i.extend(nm("cb")); i.extend([0, 0]);
    sec(2, &i);
    sec(3, &[0x01, 0x00]);
    let mut e = vec![0x01];
    e.extend(nm("run")); e.extend([0, 1]);
    sec(7, &e);
    sec(10, &[0x01, 0x06, 0x00, 0x20, 0x00, 0x10, 0x00, 0x0b]);
    std::fs::write(&w, m).unwrap();
    let wp = w.display().to_string().replace('\\', "/");
    let f = dir.join("t.juv");
    std::fs::write(&f, format!(
        "foreign \"wasm:{wp}\": run(x) -> int\n\
         def double(x): return x * 2\n\
         wasm_imp(\"{wp}\", \"cb\", double)\n\
         print(run(21))\n")).unwrap();
    let o = Command::new(juv()).arg("run").arg(&f).output().unwrap();
    let err = String::from_utf8_lossy(&o.stderr);
    assert!(err.is_empty(), "stderr: {err}");
    assert_eq!(String::from_utf8_lossy(&o.stdout).trim(), "42");
}

#[test]
fn wasm_tag_after_global_warns() {
    let dir = std::env::temp_dir().join(format!("jwtag{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let w = dir.join("t.wasm");
    let mut m = b"\x00asm\x01\x00\x00\x00".to_vec();
    let mut sec = |id: u8, p: &[u8]| { m.push(id); m.push(p.len() as u8); m.extend_from_slice(p); };
    sec(1, &[0x01, 0x60, 0x01, 0x7f, 0x01, 0x7f]); // (i32)->i32
    sec(3, &[0x01, 0x00]);
    sec(6, &[0x01, 0x7f, 0x00, 0x41, 0x00, 0x0b]); // global i32 = 0
    sec(13, &[0x01, 0x00, 0x00]);                  // tag APRÈS → warn
    sec(7, &[0x01, 0x03, b'r', b'u', b'n', 0x00, 0x00]);
    sec(10, &[0x01, 0x04, 0x00, 0x20, 0x00, 0x0b]);// local.get 0
    std::fs::write(&w, m).unwrap();
    let wp = w.display().to_string().replace('\\', "/");
    let f = dir.join("t.juv");
    std::fs::write(&f, format!("foreign \"wasm:{wp}\": run(x) -> int\nprint(run(7))\n")).unwrap();
    let o = Command::new(juv()).arg("run").arg(&f).output().unwrap();
    let err = String::from_utf8_lossy(&o.stderr);
    assert!(err.contains("Tag"), "no warning:\n{err}");
    assert_eq!(String::from_utf8_lossy(&o.stdout).trim(), "7");
}

/// Remote Node object: non-serializable `createHash` → handle;
/// `update`/`digest` chained worker-side.
#[test]
fn js_remote_object() {
    if !have_node() {
        return;
    }
    let (o, e) = run_src(
        "ro",
        "foreign \"node:crypto\": createHash(a) -> any\n\
         h = createHash(\"sha256\")\n\
         h.update(\"juv\")\n\
         print(h.digest(\"hex\"))\n",
    );
    assert!(e.is_empty(), "stderr: {e}");
    assert_eq!(
        o.trim(),
        "d47c0cbe4df750fa49cc58ace7be184552b9b7ba490351b1dccedd7c2b48b97e"
    );
}
