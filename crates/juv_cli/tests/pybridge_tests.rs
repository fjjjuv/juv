//! E2E pont Python (M7) : `foreign "python:mod": f(args) -> ty`
//! appelle un subprocess `python -c …` (args JSON stdin, résultat
//! JSON stdout). Sauté si aucun interpréteur Python n'est dispo.

use std::process::Command;

fn juv() -> &'static str {
    env!("CARGO_BIN_EXE_juv")
}

fn have_py() -> bool {
    ["python", "python3"].iter().any(|py| {
        Command::new(py)
            .arg("--version")
            .output()
            .map(|o| o.status.success())
            .unwrap_or(false)
    })
}

fn run_src(tag: &str, src: &str) -> (String, String) {
    let dir = std::env::temp_dir().join(format!("juvpy{}{}", std::process::id(), tag));
    std::fs::create_dir_all(&dir).unwrap();
    let f = dir.join("t.juv");
    std::fs::write(&f, src).unwrap();
    let o = Command::new(juv())
        .arg("run")
        .arg(&f)
        .output()
        .unwrap();
    (String::from_utf8_lossy(&o.stdout).into_owned(), String::from_utf8_lossy(&o.stderr).into_owned())
}

/// Types de base : int/float/str traversent dans les deux sens,
/// dict Juv → dict Python → JSON.
#[test]
fn py_basic_calls() {
    if !have_py() {
        return;
    }
    let (out, err) = run_src("a",
        "foreign \"python:math\": sqrt(x) -> float\n\
         foreign \"python:math\": factorial(n) -> int\n\
         foreign \"python:string\": capwords(s) -> str\n\
         print(sqrt(2.0))\nprint(factorial(10))\nprint(capwords(\"un deux\"))\n",
    );
    assert!(err.is_empty(), "stderr: {err}");
    let ls: Vec<&str> = out.lines().collect();
    assert_eq!(ls[0].parse::<f64>().unwrap(), 2.0f64.sqrt());
    assert_eq!(ls[1], "3628800");
    assert_eq!(ls[2], "Un Deux");
}

/// `-> list`/`-> any` : conteneurs reconvertis en valeurs Juv.
#[test]
fn py_list_and_any() {
    if !have_py() {
        return;
    }
    let (out, _) = run_src("b",
        "foreign \"python:json\": loads(s) -> any\n\
         foreign \"python:builtins\": sorted(l) -> list\n\
         d = loads(\"{\\\"a\\\": 1, \\\"b\\\": [1.5, 2]}\")\n\
         print(d[\"a\"], d[\"b\"][0], d[\"b\"][1])\n\
         print(sorted([3, 1, 2]))\n",
    );
    let ls: Vec<&str> = out.lines().collect();
    assert_eq!(ls[0], "1 1.5 2");
    assert_eq!(ls[1], "[1, 2, 3]");
}

/// Erreurs propres : exception Python, module absent, retour mal
/// déclaré, nom injectable refusé.
#[test]
fn py_clean_errors() {
    if !have_py() {
        return;
    }
    let (_, e) = run_src("c1", "foreign \"python:math\": sqrt(x) -> float\nsqrt(-1.0)\n");
    assert!(e.contains("foreign python"), "stderr: {e}");
    let (_, e) = run_src("c2", "foreign \"python:no_mod_xyz\": f(a) -> int\nf(1)\n");
    assert!(e.contains("ModuleNotFoundError"), "stderr: {e}");
    let (_, e) = run_src("c3", "foreign \"python:math\": factorial(n) -> str\nfactorial(2)\n");
    assert!(e.contains("expected str"), "stderr: {e}");
    let (_, e) = run_src("c4", "foreign \"python:os;system\": f(a) -> int\n");
    assert!(e.contains("invalid name"), "stderr: {e}");
}

/// Objets distants : résultat non sérialisable → handle ; `h.m(a)`,
/// `h[k]`, `h[k]=v` routés au worker Python.
#[test]
fn py_remote_objects() {
    if !have_py() {
        return;
    }
    let (o, e) = run_src(
        "ro",
        "foreign \"python:collections\": Counter(l) -> any\n\
         c = Counter([1, 1, 2, 3, 3, 3])\n\
         print(c[1], c[3])\n\
         print(c.most_common(1))\n\
         c[4] = 9\n\
         print(c[4], c.total())\n",
    );
    assert!(e.is_empty(), "stderr: {e}");
    let ls: Vec<&str> = o.lines().collect();
    assert_eq!(ls[0], "2 3");
    assert_eq!(ls[1], "[[3, 3]]");
    assert_eq!(ls[2], "9 15");
}

/// `StringIO` stateful : méthodes + état partagé entre appels.
#[test]
fn py_remote_stateful() {
    if !have_py() {
        return;
    }
    let (o, e) = run_src(
        "rs",
        "foreign \"python:io\": StringIO() -> any\n\
         s = StringIO()\n\
         s.write(\"ab\")\n\
         s.write(\"cd\")\n\
         print(s.getvalue())\n",
    );
    assert!(e.is_empty(), "stderr: {e}");
    assert_eq!(o.trim(), "abcd");
}

/// `h.attr` — lecture de propriété distante (`{"h","g"}`).
#[test]
fn py_remote_attr() {
    if !have_py() {
        return;
    }
    let (o, e) = run_src(
        "ra",
        "foreign \"python:io\": StringIO() -> any\n\
         s = StringIO()\nprint(s.closed)\ns.close()\nprint(s.closed)\n",
    );
    assert!(e.is_empty(), "stderr: {e}");
    assert_eq!(o.trim().lines().collect::<Vec<_>>(), ["false", "true"]);
}

/// `h(args)` callable + kwargs distants (`__call__` / `**kwargs`).
#[test]
fn py_callable_and_kwargs() {
    if !have_py() {
        return;
    }
    let (o, e) = run_src(
        "ck",
        "foreign \"python:operator\": itemgetter(x) -> any\n\
         foreign \"python:collections\": OrderedDict() -> any\n\
         g = itemgetter(1)\nprint(g([10, 20, 30]))\n\
         od = OrderedDict()\nod.update(x=3, y=5)\nprint(od[\"x\"], od[\"y\"])\n",
    );
    assert!(e.is_empty(), "stderr: {e}");
    assert_eq!(o.trim().lines().collect::<Vec<_>>(), ["20", "3 5"]);
}
