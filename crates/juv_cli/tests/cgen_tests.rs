//! E2E codegen C (E2) : résultat interprété == résultat natif.
//! Sauté si aucun compilateur C n'est disponible.

use std::process::Command;

fn juv() -> &'static str {
    env!("CARGO_BIN_EXE_juv")
}

fn have_cc() -> bool {
    ["cc", "gcc", "clang"].iter().any(|cc| {
        Command::new(cc)
            .arg("--version")
            .output()
            .map(|o| o.status.success())
            .unwrap_or(false)
    })
}

fn run(dir: &std::path::Path, args: &[&str]) -> (String, String, bool) {
    let o = Command::new(juv())
        .args(args)
        .current_dir(dir)
        .env("JUV_CG_DEBUG", "1")
        .output()
        .unwrap();
    eprintln!("── juv {args:?}\n[out] {}\n[err] {}",
        String::from_utf8_lossy(&o.stdout),
        String::from_utf8_lossy(&o.stderr));
    (
        String::from_utf8_lossy(&o.stdout).into_owned(),
        String::from_utf8_lossy(&o.stderr).into_owned(),
        o.status.success(),
    )
}

fn dir(tag: &str) -> std::path::PathBuf {
    let d = std::env::temp_dir()
        .join(format!("juv_cgen_{}_{}", std::process::id(), tag));
    std::fs::create_dir_all(&d).unwrap();
    d
}

/// Bannières cristal dans les deux langues (défaut EN, FR possible
/// via JUV_LANG / ~/.juv/config hérités du process de test).
fn crystal_banner(err: &str) -> bool {
    err.contains("fn compilées") || err.contains("fns compiled")
}
fn crystal_banner_n(err: &str, n: usize) -> bool {
    err.contains(&format!("{n} fn compilées")) || err.contains(&format!("{n} fns compiled"))
}

const FIB: &str = "def fib(n):\n    if n < 2:\n        return n\n    return fib(n-1) + fib(n-2)\nprint(fib(20))\n";

/// Interprété == compilé : `juv trace` puis `juv run --crystal`
/// doivent produire la même sortie que `juv run`.
#[test]
fn crystal_matches_interpreter() {
    if !have_cc() {
        return; // pas de compilateur C → test sauté
    }
    let d = dir("a");
    std::fs::write(d.join("f.juv"), FIB).unwrap();
    let (i_out, _, i_ok) = run(&d, &["run", "f.juv"]);
    assert!(i_ok);
    run(&d, &["trace", "f.juv"]);
    let (c_out, c_err, c_ok) = run(&d, &["run", "--crystal", "f.juv"]);
    assert_eq!(c_out, i_out, "sortie native ≠ interprétée");
    assert!(c_ok && crystal_banner(&c_err));
    std::fs::remove_dir_all(&d).ok();
}

/// Une fn hors périmètre (`print`) reste interprétée pendant que la
/// fn supportée part en natif — le programme garde le même résultat.
#[test]
fn unsupported_fn_stays_interpreted() {
    if !have_cc() {
        return;
    }
    let d = dir("b");
    std::fs::write(
        d.join("f.juv"),
        "def fib(n):\n    if n < 2:\n        return n\n    return fib(n-1) + fib(n-2)\ndef show(n):\n    print(\"fib =\", n)\nshow(fib(10))\n",
    )
    .unwrap();
    run(&d, &["trace", "f.juv"]);
    let (out, _, ok) = run(&d, &["run", "--crystal", "f.juv"]);
    assert!(ok);
    assert_eq!(out.trim(), "fib = 55");
    std::fs::remove_dir_all(&d).ok();
}

/// Déopt douce (C9) : signature inconnue → l'appel retombe sur
/// l'interpréteur (note [déopt] sur stderr), le programme continue.
#[test]
fn crystal_deopts_to_interpreter() {
    if !have_cc() {
        return;
    }
    let d = dir("c");
    std::fs::write(d.join("f.juv"), "def f(x):\n    return x\nprint(f(5))\n").unwrap();
    run(&d, &["trace", "f.juv"]);
    std::fs::write(d.join("f.juv"), "def f(x):\n    return x\nprint(f(\"yo\"))\n").unwrap();
    let (out, err, ok) = run(&d, &["run", "--crystal", "f.juv"]);
    assert!(ok, "la déopt ne doit pas casser le programme : {err}");
    assert_eq!(out.trim(), "yo");
    assert!(err.contains("deopt") && err.contains("broken crystal"));
    std::fs::remove_dir_all(&d).ok();
}

/// Float natif : sig "float" → double en C ; int → ret Float (`/`)
/// et sig mixte int+float → résultats strictement égaux à l'interprété.
#[test]
fn float_and_mixed_sigs_compile() {
    if !have_cc() {
        return;
    }
    let d = dir("f");
    std::fs::write(
        d.join("f.juv"),
        "def sq(x):\n    return x * x\ndef half(n):\n    return n / 2\ndef scale(a, b):\n    return a * b + b\n\
         print(sq(2.5), half(7), scale(3, 1.5))\nfor i in range(10):\n    sq(2.5)\n    half(7)\n    scale(3, 1.5)\n",
    )
    .unwrap();
    let (i_out, _, i_ok) = run(&d, &["run", "f.juv"]);
    assert!(i_ok);
    run(&d, &["trace", "f.juv"]);
    let (c_out, c_err, c_ok) = run(&d, &["run", "--crystal", "f.juv"]);
    assert_eq!(c_out, i_out, "sortie native ≠ interprétée");
    assert!(c_ok && crystal_banner_n(&c_err, 3));
    std::fs::remove_dir_all(&d).ok();
}

/// Listes natif (v0 lecture seule) : `list<int>` → buffer `[len|data]`,
/// `xs[i]`/`len`/`for x in xs` — résultat identique à l'interprété.
/// NB : `smax` doit travailler sa liste à chaque appel → grosse liste
/// pour stresser la conversion Rust→C (10k éléments).
#[test]
fn list_int_compiles_native() {
    if !have_cc() {
        return;
    }
    let d = dir("h");
    std::fs::write(
        d.join("f.juv"),
        "def smax(xs):\n    mut m = xs[0]\n    for x in xs:\n        if x > m:\n            m = x\n    return m\ndef total(xs):\n    mut t = 0\n    for x in xs:\n        t += x\n    return t\ndef pick(xs, i):\n    return xs[i] + len(xs)\n\
         xs = []\nfor i in range(10000):\n    xs.push(i)\nprint(smax(xs), total(xs), pick([5, 7], 0))\n\
         for i in range(9):\n    smax(xs)\n    total(xs)\n    pick([5, 7], 0)\n",
    )
    .unwrap();
    let (i_out, _, i_ok) = run(&d, &["run", "f.juv"]);
    assert!(i_ok);
    run(&d, &["trace", "f.juv"]);
    let (c_out, c_err, c_ok) = run(&d, &["run", "--crystal", "f.juv"]);
    assert_eq!(c_out, i_out, "sortie native ≠ interprétée");
    assert!(c_ok && crystal_banner(&c_err), "err: {c_err}");
    std::fs::remove_dir_all(&d).ok();
}

/// C8 : `.gspdb` présent → `juv run` cristallise sans `--crystal` ;
/// `--no-crystal` le désactive.
#[test]
fn auto_crystal_on_gspdb() {
    if !have_cc() {
        return;
    }
    let d = dir("g");
    std::fs::write(d.join("f.juv"), FIB).unwrap();
    run(&d, &["trace", "f.juv"]);
    let (out, err, ok) = run(&d, &["run", "f.juv"]);
    assert!(ok && crystal_banner(&err), "auto-cristal: {err}");
    assert_eq!(out.trim(), "6765");
    let (_, err, _) = run(&d, &["run", "--no-crystal", "f.juv"]);
    assert!(!crystal_banner(&err), "--no-crystal: {err}");
    std::fs::remove_dir_all(&d).ok();
}

/// Mutation native : `xs[i]=v` (+négatif), `xs.push(v)` avec retry
/// capacité, write-back dans la liste Juv après l'appel.
#[test]
fn list_mutation_native() {
    if !have_cc() {
        return;
    }
    let d = dir("m");
    std::fs::write(
        d.join("f.juv"),
        "def double_up(xs):\n    mut i = 0\n    while i < len(xs):\n        xs[i] = xs[i] * 2\n        i = i + 1\n    return 0\n\
         def fill(xs, n):\n    for i in range(0, n):\n        xs.push(i * i)\n    return 0\n\
         def neg(xs):\n    xs[-1] = 99\n    return xs[-1]\n\
         xs = [1, 2, 3]\nprint(double_up(xs), xs)\nys = []\nprint(fill(ys, 300), len(ys), ys[299])\n\
         print(neg(xs), xs)\nfor i in range(9):\n    w = [1, 2, 3]\n    double_up(w)\n    fill(w, 2)\n    neg(w)\n",
    )
    .unwrap();
    let (i_out, _, i_ok) = run(&d, &["run", "f.juv"]);
    assert!(i_ok);
    run(&d, &["trace", "f.juv"]);
    let (c_out, c_err, c_ok) = run(&d, &["run", "--crystal", "f.juv"]);
    assert_eq!(c_out, i_out, "sortie native ≠ interprétée");
    assert!(c_ok && crystal_banner(&c_err), "err: {c_err}");
    assert!(c_out.contains("[2, 4, 6]"), "out: {c_out}");
    assert!(c_out.contains("300 89401"), "out: {c_out}");
    assert!(c_out.contains("99 [2, 4, 99]"), "out: {c_out}");
    std::fs::remove_dir_all(&d).ok();
}

/// Dicts/sets natifs : `dict<int|str,int|float>` → buffer paires
/// `[err|len|cap | k0,v0,…]` (`d[k]`/`d[k]=v` + insertion/`in`/`len`/
/// `for k`/`for k,v` + write-back), `set<int>`/`set<str>` → buffer
/// trié (`in`/`for`/`len`, lecture seule). Sig dict avec virgule
/// interne : `parse_sig` split au niveau top uniquement.
#[test]
fn dict_set_compile_native() {
    if !have_cc() {
        return;
    }
    let d = dir("ds");
    std::fs::write(
        d.join("f.juv"),
        "def sum_ii(d):\n    t = 0\n    for k, v in d:\n        t += v\n    return t\n\
         def get_ii(d, k):\n    return d[k]\n\
         def inc_ii(d, k):\n    if k in d:\n        d[k] = d[k] + 1\n    else:\n        d[k] = 1\n    return d[k]\n\
         def sum_si(d):\n    t = 0\n    for k, v in d:\n        t += v\n    return t\n\
         def has_i(s, x):\n    return x in s\n\
         def sum_i(s):\n    t = 0\n    for x in s:\n        t += x\n    return t\n\
         def fill(d, n):\n    for i in range(n):\n        d[i] = i * 2\n    return len(d)\n\
         d1 = {3: 30, 1: 10, 2: 20}\nd2 = {\"b\": 2, \"a\": 1}\ns1 = {3, 1, 2}\nd4 = {}\n\
         for i in range(9):\n    sum_ii(d1)\n    get_ii(d1, 2)\n    inc_ii(d1, 5)\n    sum_si(d2)\n    has_i(s1, 2)\n    has_i(s1, 9)\n    sum_i(s1)\n    fill(d4, 200)\n\
         print(sum_ii(d1), get_ii(d1, 2), inc_ii(d1, 5))\n\
         print(sum_si(d2), has_i(s1, 2), has_i(s1, 9), sum_i(s1))\n\
         print(len(d4), d4[199])\n",
    )
    .unwrap();
    let (i_out, _, i_ok) = run(&d, &["run", "f.juv"]);
    assert!(i_ok);
    run(&d, &["trace", "f.juv"]);
    let (c_out, c_err, c_ok) = run(&d, &["run", "--crystal", "f.juv"]);
    assert_eq!(c_out, i_out, "sortie native ≠ interprétée");
    assert!(c_ok && crystal_banner(&c_err), "err: {c_err}");
    assert!(c_out.contains("69 20 10"), "out: {c_out}");
    assert!(c_out.contains("3 true false 6"), "out: {c_out}");
    assert!(c_out.contains("200 398"), "out: {c_out}");
    std::fs::remove_dir_all(&d).ok();
}

/// Retours de collections : `return {k: v}` / `{e}` littéraux
/// (buffer `juv_rb` → dict/set Juv) + passthrough `return d`
/// d'un param dict (ptr du buffer d'entrée → dict frais).
#[test]
fn ret_collections_native() {
    if !have_cc() {
        return;
    }
    let d = dir("retc");
    std::fs::write(
        d.join("f.juv"),
        "def mk_d():\n    return {1: 10, 2: 20}\n\
         def mk_df():\n    return {1: 1.5, 9: 9.5}\n\
         def mk_ds():\n    return {\"a\": 7}\n\
         def mk_s():\n    return {4, 5, 6}\n\
         def mk_ss():\n    return {\"x\", \"y\"}\n\
         def swap(d):\n    d[9] = 99\n    return d\n\
         def mk_bad():\n    return {1: 10, \"a\": 2}\n\
         for i in range(10):\n    a = mk_d()\n    b = mk_df()\n    c = mk_ds()\n    e = mk_s()\n    f = mk_ss()\n    h = swap({0: 1})\n    z = mk_bad()\n\
         print(a[1], a[2], b[9], c[\"a\"])\n\
         print(len(e), 5 in e, \"x\" in f, h[9], z[\"a\"])\n",
    )
    .unwrap();
    let (i_out, _, i_ok) = run(&d, &["run", "f.juv"]);
    assert!(i_ok);
    run(&d, &["trace", "f.juv"]);
    let (c_out, c_err, c_ok) = run(&d, &["run", "--crystal", "f.juv"]);
    assert_eq!(c_out, i_out, "sortie native ≠ interprétée");
    assert!(c_ok && crystal_banner(&c_err), "err: {c_err}");
    assert!(c_out.contains("10 20 9.5 7"), "out: {c_out}");
    assert!(c_out.contains("3 true true 99 2"), "out: {c_out}");
    std::fs::remove_dir_all(&d).ok();
}

/// `xs[i]` hors limites en natif → err=1 → erreur FR propre. La
/// trace est prise sur une version saine ; le `.gspdb` est copié
/// vers une version dont l'appel déborde — la fn compilée tourne
/// en natif et le buffer `err` remonte l'erreur.
#[test]
fn list_oob_native_errors() {
    if !have_cc() {
        return;
    }
    let ok = dir("o1");
    std::fs::write(
        ok.join("f.juv"),
        "def bad(xs, i):\n    return xs[i]\nprint(bad([1], 0))\nfor i in range(9):\n    bad([1], 0)\n",
    )
    .unwrap();
    run(&ok, &["trace", "f.juv"]);
    let d = dir("o2");
    std::fs::write(
        d.join("f.juv"),
        "def bad(xs, i):\n    return xs[i]\nprint(bad([1], 99))\n",
    )
    .unwrap();
    std::fs::copy(ok.join("f.gspdb"), d.join("f.gspdb")).unwrap();
    let (_, c_err, c_ok) = run(&d, &["run", "--crystal", "f.juv"]);
    assert!(
        !c_ok && c_err.contains("out of bounds") && c_err.contains("native"),
        "err: {c_err}"
    );
    std::fs::remove_dir_all(&ok).ok();
    std::fs::remove_dir_all(&d).ok();
}

/// Retour implicite (idiome Juv `def f(n): n*n`, `if` terminal) —
/// l'`ExprStmt` de queue ≡ `return` ; `If`/`Seq` propagent la queue.
/// Une queue sans valeur (`print`) reste interprétée, sortie égale.
#[test]
fn implicit_return_compiles() {
    if !have_cc() {
        return;
    }
    let d = dir("imp");
    std::fs::write(
        d.join("f.juv"),
        "def sq(n): n * n\n\
         def sgn(n):\n    if n >= 0:\n        1\n    else:\n        0 - 1\n\
         def dbl(n):\n    x = n * 2\n    x + 1\n\
         def sh(n):\n    print(\"sh\", n)\n\
         print(sq(6), sgn(-3), sgn(9), dbl(20), sh(7))\n\
         for i in range(9):\n    sq(i)\n    sgn(i)\n    dbl(i)\n    sh(i)\n",
    )
    .unwrap();
    let (i_out, _, i_ok) = run(&d, &["run", "f.juv"]);
    assert!(i_ok);
    run(&d, &["trace", "f.juv"]);
    let (c_out, c_err, c_ok) = run(&d, &["run", "--crystal", "f.juv"]);
    assert_eq!(c_out, i_out, "sortie native ≠ interprétée");
    // sq + sgn + dbl cristallisent ; sh (queue `print` = none) non.
    assert!(c_ok && crystal_banner_n(&c_err, 3), "err: {c_err}");
    std::fs::remove_dir_all(&d).ok();
}
