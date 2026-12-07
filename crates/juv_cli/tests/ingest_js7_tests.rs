//! X1-JS v7 — séparateurs numériques `1_000`/`0xFF_F`, opérateur
//! virgule `(a, b)` → `jseq` (+ assign-walrus `cexpr`),
//! `arguments` → `*arguments` + prologue `jget`, `a[i]` lecture
//! → `jget` (hors-limites/absent → none = `undefined`).

use std::process::Command;

fn juv() -> &'static str {
    env!("CARGO_BIN_EXE_juv")
}

fn dir(tag: &str) -> std::path::PathBuf {
    let d = std::env::temp_dir()
        .join(format!("juv_ingjs7_{}_{}", std::process::id(), tag));
    std::fs::create_dir_all(&d).unwrap();
    d
}

/// `ingest t.js` → contenu de `t.juv` (ou stderr si échec).
fn ingest(dir: &std::path::Path, src: &str) -> (i32, String, std::path::PathBuf) {
    let f = dir.join("t.js");
    std::fs::write(&f, src).unwrap();
    let o = Command::new(juv())
        .args(["ingest", f.to_str().unwrap()])
        .output()
        .unwrap();
    let j = f.with_extension("juv");
    let body = if j.exists() {
        std::fs::read_to_string(&j).unwrap()
    } else {
        String::from_utf8_lossy(&o.stderr).into_owned()
    };
    (o.status.code().unwrap_or(-1), body, j)
}

/// `1_000`/`0xFF_F`, `(a+=5, a*2)`/`(a=3, a+1)` walrus, `arguments`
/// (défauts+rest), `arr[OOB]`/`arr[-1]` → none, `o[k]` dict/objet.
#[test]
fn js_v7_seq_arguments() {
    let d = dir("seq");
    let (code, out, j) = ingest(
        &d,
        "let n = 1_000_000\n\
         console.log(n, 0xFF_F)\n\
         let a = 0, b\n\
         b = (a += 5, a * 2)\n\
         let c = (a = 3, a + 1)\n\
         console.log(a, b, c)\n\
         function f() { console.log(arguments.length, arguments[0], arguments[2]) }\n\
         f(1, 2, 3)\n\
         f(9)\n\
         function g(x, y = 5, ...r) { console.log(x, y, r, arguments.length) }\n\
         g(1, 2, 3, 4)\n\
         g(7)\n\
         let arr = [10, 20]\n\
         console.log(arr[0], arr[5], arr[-1])\n\
         let o = {}\n\
         o[\"k\"] = 8\n\
         console.log(o.k, o[\"k\"])\n",
    );
    assert_eq!(code, 0, "ingest échoue : {out}");
    for want in [
        "b = jseq(",
        "def f(*arguments):",
        "x = jget(arguments, 0)",
        "r = arguments[2:]",
        "jget(arr, 5)",
    ] {
        assert!(out.contains(want), "manque `{want}` dans :\n{out}");
    }
    let r = Command::new(juv()).args(["run", j.to_str().unwrap()]).output().unwrap();
    assert!(r.status.success(), "run : {}", String::from_utf8_lossy(&r.stderr));
    assert_eq!(
        String::from_utf8_lossy(&r.stdout),
        "1000000 4095\n3 10 4\n3 1 3\n1 9 none\n1 2 [3, 4] 4\n7 5 [] 1\n\
         10 none none\n8 8\n",
        "sortie inattendue"
    );
}

/// `switch` : `Match` sans fallthrough ; `for _swo` + drapeaux
/// `_swf`/`_swm` avec fallthrough (break interne = sortie du
/// `for`). `let f = function…`/`let C = class…` → `def`/`class`.
#[test]
fn js_v7_switch_fnexpr() {
    let d = dir("sw");
    let (code, out, j) = ingest(
        &d,
        "let x = 2\n\
         switch (x) {\n\
           case 1: console.log(\"one\"); break;\n\
           case 2: console.log(\"two\");\n\
           case 3: console.log(\"three\"); break;\n\
           default: console.log(\"d\");\n\
         }\n\
         switch (x) { case 9: console.log(\"nine\"); break; default: console.log(\"def2\") }\n\
         let f = function(n) { return n * 2 }\n\
         console.log(f(21))\n\
         let C = class { m() { return 9 } }\n\
         console.log(new C().m())\n",
    );
    assert_eq!(code, 0, "ingest échoue : {out}");
    for want in [
        "for _swo in range(1):",
        "_swf = true",
        "match x:",
        "def f(n):",
        "class C:",
    ] {
        assert!(out.contains(want), "manque `{want}` dans :\n{out}");
    }
    let r = Command::new(juv()).args(["run", j.to_str().unwrap()]).output().unwrap();
    assert!(r.status.success(), "run : {}", String::from_utf8_lossy(&r.stderr));
    assert_eq!(
        String::from_utf8_lossy(&r.stdout),
        "two\nthree\ndef2\n42\n9\n",
        "sortie inattendue"
    );
}

/// v12 — `static`/`get`/`set` de classe : méthode sans `self`,
/// attribut `static x = e` (fix assign local corps de classe),
/// `get x`/`set x` → `get_x`/`set_x` appelés par `jget`/`jset`,
/// `arr[10]=v` extension de trous.
#[test]
fn js_v7_static_accessors() {
    let d = dir("static");
    let (code, out, j) = ingest(
        &d,
        "class C {\n\
           static count = 0;\n\
           static make() { return \"mk\" }\n\
           constructor(n) { this._n = n }\n\
           get n() { return this._n * 2 }\n\
           set n(v) { this._n = v + 1 }\n\
         }\n\
         let c = new C(5)\n\
         console.log(C.make(), C.count)\n\
         console.log(c.n)\n\
         c.n = 10\n\
         console.log(c.n, c._n)\n\
         let arr = [1, 2]\n\
         arr[5] = 9\n\
         console.log(arr.length, arr[3], arr[5])\n\
         class D { get() { return \"real\" } }\n\
         console.log(new D().get())\n",
    );
    assert_eq!(code, 0, "ingest échoue : {out}");
    for want in [
        "count = 0",
        "def make():",
        "def get_n(self):",
        "def set_n(self, v):",
        "jget(C, \"count\")",
        "jset(c, \"n\", 10)",
        "jset(arr, 5, 9)",
        "def get(self):",
    ] {
        assert!(out.contains(want), "manque `{want}` dans :\n{out}");
    }
    let r = Command::new(juv()).args(["run", j.to_str().unwrap()]).output().unwrap();
    assert!(r.status.success(), "run : {}", String::from_utf8_lossy(&r.stderr));
    assert_eq!(
        String::from_utf8_lossy(&r.stdout),
        "mk 0\n10\n22 11\n6 none 9\nreal\n",
        "sortie inattendue"
    );
}

/// v13 : labels `break`/`continue`, `continue` dans un case de
/// switch (sentinelle `_Lc_JCnt`), `+` JS → `jadd` (concat/coerce).
#[test]
fn js_v7_labels_switch_cont_jadd() {
    let d = dir("v13");
    let src = "let acc = \"\";
outer: for (let i = 0; i < 3; i++) {
    switch (i) {
        case 0:
            for (let j = 0; j < 3; j++) { if (j == 1) continue; acc += \"j\" + j; }
            continue;
        case 1: acc += \"x\"; continue outer;
        case 2: acc += \"z\";
    }
    acc += \"!\";
}
console.log(acc, 1 + null, \"n=\" + 5.0);
inner: for (let a = 0; a < 3; a++) {
    deep: for (let b = 0; b < 3; b++) {
        if (b == 1) continue deep;
        if (a == 2) break inner;
        console.log(a, b);
    }
}
lbl2: { console.log(\"in\"); break lbl2; console.log(\"no\"); }";
    let (_, _, j) = ingest(&d, src);
    let r = Command::new(juv()).args(["run", j.to_str().unwrap()]).output().unwrap();
    assert!(r.status.success(), "run échoué : {:?}", r);
    assert_eq!(
        String::from_utf8_lossy(&r.stdout),
        "j0j2xz! 1 n=5\n0 0\n0 2\n1 0\n1 2\nin\n",
        "sortie inattendue"
    );
}

/// v14 : littéral objet→classe (`{x, m(){}, get/set, f:function}`),
/// `static {}` bloc, `typeof` sur nom non lié, IIFE.
#[test]
fn js_v7_objcls_static_typeof() {
    let d = dir("v14");
    let src = "let o = { x: 5, m(a) { return this.x + a }, g: function(n) { return n * 2 } };
console.log(o.m(1), o.g(3));
let p = { get v() { return 42 }, set v(x) { this._v = x } };
p.v = 9; console.log(p.v, p._v);
class S { static { let n = 2; S.total = n * 5 } static inc() { S.total += 1 } }
S.inc(); console.log(S.total);
console.log(typeof 1, typeof qq, typeof []);
let r = (function(n) { return n + n })(3);
console.log(r);";
    let (_, _, j) = ingest(&d, src);
    let r = Command::new(juv()).args(["run", j.to_str().unwrap()]).output().unwrap();
    assert!(r.status.success(), "run échoué : {:?}", r);
    assert_eq!(
        String::from_utf8_lossy(&r.stdout),
        "6 6\n42 9\n11\nnumber undefined object\n6\n",
        "sortie inattendue"
    );
}

/// v15 : littéral regex `/…/` → `jre_new` + méthodes `test`/`exec`/
/// `match`/`search`/`replace`/`split` (moteur maison `jre`/`jrem`).
#[test]
fn js_v7_regex() {
    let d = dir("re");
    let src = "let re = /\\d+/;
console.log(re.test('abc123'), re.test('abc'));
let m = re.exec('a12b34');
console.log(m[0], m[1]);
console.log('a1b22c333'.match(/\\d+/g));
console.log('a1b22'.replace(/(\\d+)/, '[$1]'));
console.log('a,b;c'.split(/[,;]/));
console.log('foo bar'.replace(/(\\w+) (\\w+)/, '$2 $1'));
let r2 = new RegExp('o+', 'gi');
console.log(r2.test('FOO'), r2.source, r2.global);
console.log('aa'.match(/(a)(b)?/), 10 / 2);
console.log('<a><b>'.match(/<.+?>/g), 'x'.match(/\\bcat\\b/));";
    let (_, _, j) = ingest(&d, src);
    let r = Command::new(juv()).args(["run", j.to_str().unwrap()]).output().unwrap();
    assert!(r.status.success(), "run échoué : {:?}", r);
    assert_eq!(
        String::from_utf8_lossy(&r.stdout),
        "true false\n12 none\n[1, 22, 333]\na[1]b22\n[a, b, c]\nbar foo\ntrue o+ true\n[a, a, none] 5.0\n[<a>, <b>] none\n",
        "sortie inattendue"
    );
}

/// v16 : `x = {m(){}}` hors `let` + `{a:{n(){}}}` imbriqué →
/// classes `_O_`/`_O_<nm>_<k>` ; `it.next()` itérateur JS
/// (`jgen`/`jnext`/`jvalues`) ; `export {a} from 'm'` ré-export.
#[test]
fn js_v7_objcls_iter() {
    let d = dir("it");
    let src = "x = {m() { return this.v }, v: 3};
console.log(x.m());
let o = {a: {n() { return 9 }}, b: 2};
console.log(o.a.n(), o.b);
function* g() { yield 10; yield 20; }
let it = g();
let r = it.next();
console.log(r.value, r.done);
console.log(it.next().value, it.next().done, it.next().done);
for (const v of g()) console.log('v', v);
class C { next() { return 42 } }
console.log(new C().next());";
    let (_, _, j) = ingest(&d, src);
    let r = Command::new(juv()).args(["run", j.to_str().unwrap()]).output().unwrap();
    assert!(r.status.success(), "run échoué : {:?}", r);
    assert_eq!(
        String::from_utf8_lossy(&r.stdout),
        "3\n9 2\n10 false\n20 true true\nv 10\nv 20\n42\n",
        "sortie inattendue"
    );
}

#[test]
fn js_v8_priv_symbol() {
    let d = dir("priv");
    let src = "let a = {}; a.set(9, 8); console.log(a);\nclass A { #n = 7; getN() { return this.#n; } setN(v) { this.#n = v; } }\nlet x = new A();\nx.setN(9);\nconsole.log(x.getN());\nlet s = Symbol('d');\nlet d2 = {};\nd2[s] = 5;\nconsole.log(d2[s]);\nlet k = Symbol.for('k');\nconsole.log(Symbol.for('k') === k, Symbol.keyFor(k));\nconsole.log(Symbol() === Symbol());";
    let (_, _, j) = ingest(&d, src);
    let r = Command::new(juv()).args(["run", j.to_str().unwrap()]).output().unwrap();
    assert!(r.status.success(), "run échoué : {:?}", r);
    assert_eq!(
        String::from_utf8_lossy(&r.stdout),
        "{9: 8}\n9\n5\ntrue k\nfalse\n",
        "sortie inattendue"
    );
}

/// v17b : `export * from 'm'` résolu par nom (relecture du module
/// `.js` → `n = _im.n`) ; `export {a as b}` local lie `b = a`.
#[test]
fn js_v8_export_star() {
    let d = dir("exs");
    let dep = d.join("dep.js");
    std::fs::write(&dep, "export function add(a, b) { return a + b; }\nexport const K = 10;\nexport { add as plus };\nexport class Pt { constructor() { this.z = 1 } }").unwrap();
    Command::new(juv()).args(["ingest", dep.to_str().unwrap()])
        .output().unwrap();
    let (_, _, j) = ingest(&d, "export * from './dep.js';\nconsole.log(add(2, 3), K, plus(1, 1));\nconsole.log(new Pt().z);");
    let r = Command::new(juv()).args(["run", j.to_str().unwrap()])
        .output().unwrap();
    assert!(r.status.success(), "run échoué : {:?}", r);
    assert_eq!(String::from_utf8_lossy(&r.stdout), "5 10 2\n1\n",
        "sortie inattendue");
}
