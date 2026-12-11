//! Régressions VM — processus `juv run` (VM = moteur par défaut).

use std::process::Command;

fn juv() -> &'static str {
    env!("CARGO_BIN_EXE_juv")
}

fn run(dir: &std::path::Path, args: &[&str]) -> (String, String, bool) {
    let o = Command::new(juv())
        .args(args)
        .current_dir(dir)
        .output()
        .unwrap();
    (
        String::from_utf8_lossy(&o.stdout).into_owned(),
        String::from_utf8_lossy(&o.stderr).into_owned(),
        o.status.success(),
    )
}

fn dir(tag: &str) -> std::path::PathBuf {
    let d = std::env::temp_dir()
        .join(format!("juv_vm_{}_{}", std::process::id(), tag));
    std::fs::create_dir_all(&d).unwrap();
    d
}

/// `v = a if c else b` dans une fn compilée : le `Jmp` de la
/// branche then ciblait le `Store` final — absorbé par le peephole
/// (`SBin2+Store` → `SBin2St`) → le saut exécutait l'instr du
/// else : `1+2+3+4` rendait `-8`. Fix : aucune cible de saut
/// n'est fusionnée en milieu de fenêtre (`vmp.rs`).
#[test]
fn vm_ternary_branch_not_swapped() {
    let d = dir("ternary");
    let f = d.join("t.juv");
    std::fs::write(&f, concat!(
        "def f(n):\n    n * 10\n",
        "def ex(p):\n",
        "    mut v = f(p)\n",
        "    mut i = 0\n",
        "    while i < 2:\n",
        "        op = \"+\"\n",
        "        r = f(i + 1)\n",
        "        v = v + r if op == \"+\" else v - r\n",
        "        i = i + 1\n",
        "    v\n",
        "print(ex(1.0))\n",
    ))
    .unwrap();
    let (out, err, ok) = run(&d, &["run", "t.juv"]);
    assert!(ok, "stderr: {err}");
    assert_eq!(out.trim(), "40.0");
    // interpréteur : même résultat
    let (out2, _, ok2) = run(&d, &["run", "--no-vm", "t.juv"]);
    assert!(ok2);
    assert_eq!(out2.trim(), "40.0");
}

/// `for` imbriqué sur résultat d'appel : `Next` sur Done dépilait
/// l'itérateur en PLUS du `PopIter` final → l'itérateur externe
/// mourait → `itérateur manquant` dès le 2ᵉ passage.
#[test]
fn vm_nested_for_over_call() {
    let d = dir("nestedfor");
    let f = d.join("n.juv");
    std::fs::write(&f, concat!(
        "def items():\n    [10, 20]\n",
        "for x in [1, 2]:\n",
        "    for y in items():\n",
        "        print(x, y)\n",
    ))
    .unwrap();
    let (out, err, ok) = run(&d, &["run", "n.juv"]);
    assert!(ok, "stderr: {err}");
    assert_eq!(out, "1 10\n1 20\n2 10\n2 20\n");
}
