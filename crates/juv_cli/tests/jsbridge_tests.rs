//! E2E pont Node.js (M7) : `foreign "node:mod": f(args) -> ty`
//! appelle `node -e` (require, JSON stdin/stdout). Sauté sans node.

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

/// Erreurs propres : module absent, arité, injection.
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
    assert!(e.contains("nom invalide"), "stderr: {e}");
}

/// Objet distant Node : `createHash` non sérialisable → handle ;
/// `update`/`digest` chaînés côté worker.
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
