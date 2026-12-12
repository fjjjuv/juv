//! X1-C v0 — lexer (`#` 전처리/`#define` 치환, `//` `/* */`,
//! suffixes `uUlLfF`, `->`), Pratt exprs (`||`/`&&`/`?:`/비트/
//! 캐스트 통과/`++`/`--`→`__walrus`), stmts (`if`/`while`/`do`/
//! `for`→`range`/`switch`→If-chain/`break`/`continue`), 선언
//! (`int a[n]`→`[0]*n`, `struct`→Dict), `printf`→`cprintf`.

use std::process::Command;

fn juv() -> &'static str {
    env!("CARGO_BIN_EXE_juv")
}

fn dir(tag: &str) -> std::path::PathBuf {
    let d = std::env::temp_dir()
        .join(format!("juv_ingc_{}_{}", std::process::id(), tag));
    std::fs::create_dir_all(&d).unwrap();
    d
}

/// `ingest t.c` → contents of `t.juv` (or stderr on failure).
fn ingest(dir: &std::path::Path, src: &str) -> (i32, String, std::path::PathBuf) {
    let f = dir.join("t.c");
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

/// Functions, `#define`, arrays, struct→Dict (`jget`/`jset`),
/// `for` canonique→`range` + descendant, `do..while`, `switch`,
/// `+=`/`<<=`, ternary, `++`/`--`, formatted `printf`.
#[test]
fn c_v0_procedural() {
    let d = dir("proc");
    let (code, out, j) = ingest(
        &d,
        "#include <stdio.h>\n\
         #define MAX 5\n\
         struct P { int x, y; };\n\
         int add(int a, int b) { return a + b; }\n\
         int fib(int n) { if (n < 2) return n; return fib(n-1) + fib(n-2); }\n\
         int main(void) {\n\
         int i, j = 2;\n\
         int arr[3] = {1, 2, 3};\n\
         int rest[2];\n\
         struct P p = {10, 20};\n\
         printf(\"sum=%d\\n\", add(3, 4));\n\
         printf(\"fib=%d p=%d\\n\", fib(10), p.x + p.y);\n\
         for (i = 0; i < 3; i++) { printf(\"a%d=%d\\n\", i, arr[i]); }\n\
         for (i = MAX; i >= 0; i -= 2) { printf(\"d%d\\n\", i); }\n\
         i = 0;\n\
         while (i < 2) { printf(\"w%d\\n\", i); i++; }\n\
         do { printf(\"once\\n\"); } while (0);\n\
         switch (j) {\n\
         case 1: printf(\"one\\n\"); break;\n\
         case 2: printf(\"two\\n\"); break;\n\
         default: printf(\"other\\n\"); break;\n\
         }\n\
         j += 3;\n\
         j <<= 1;\n\
         printf(\"j=%d t=%s\\n\", j, j > 5 ? \"big\" : \"small\");\n\
         int k = 5;\n\
         printf(\"pre=%d post=%d k=%d\\n\", ++k, k++, k);\n\
         printf(\"neg=%d hex=%x\\n\", -j, 255);\n\
         return 0;\n\
         }\n",
    );
    assert_eq!(code, 0, "ingest failed: {out}");
    for want in [
        "cprintf(\"sum=%d\\n\", add(3, 4))",
        "for i in range(0, 3):",
        "for i in range(5, (0 - 1), (0 - 2)):",
        "p = {\"x\": 10, \"y\": 20}",
        "jget(p, \"x\")",
        "j = shl(j, 1)",
        "__walrus(\"k\", (k + 1))",
        "elif (j == 2):",
        "main()",
    ] {
        assert!(out.contains(want), "missing `{want}` in:\n{out}");
    }
    let r = Command::new(juv()).args(["run", j.to_str().unwrap()]).output().unwrap();
    assert!(r.status.success(), "run : {}", String::from_utf8_lossy(&r.stderr));
    assert_eq!(
        String::from_utf8_lossy(&r.stdout),
        "sum=7\nfib=55 p=30\na0=1\na1=2\na2=3\nd5\nd3\nd1\nw0\nw1\nonce\n\
         two\nj=10 t=big\npre=6 post=6 k=7\nneg=-10 hex=ff\n",
        "unexpected output"
    );
}

/// `struct` without init → empty Dict + `jset`, `&`/`*` passed,
/// `arr[i]=v`/`s.f=v` 대입, `if/else`, `for` 비표준→while 폴백,
/// `continue`, 비트 연산, `&&`/`||`.
#[test]
fn c_v0_members_assign() {
    let d = dir("mem");
    let (code, out, j) = ingest(
        &d,
        "struct Q { int a; };\n\
         int main() {\n\
         struct Q q;\n\
         q.a = 3;\n\
         int a[4];\n\
         a[1] = 7;\n\
         a[0] = a[1] + 1;\n\
         printf(\"%d %d %d\\n\", q.a, a[0], a[1]);\n\
         int x = 6 & 3, y = 1 | 4, z = 9 ^ 5;\n\
         printf(\"%d %d %d\\n\", x, y, z);\n\
         printf(\"%d\\n\", x > 1 && y > 1 || z < 0);\n\
         for (int i = 0; i < 5; i++) { if (i == 2) continue; printf(\"c%d\\n\", i); }\n\
         int i = 0;\n\
         for (;;) { if (i >= 3) break; printf(\"f%d\\n\", i); i++; }\n\
         if (x == 2) printf(\"yes\\n\"); else printf(\"no\\n\");\n\
         return 0;\n\
         }\n",
    );
    assert_eq!(code, 0, "ingest failed: {out}");
    for want in [
        "q = {}",
        "jset(q, \"a\", 3)",
        "a[1] = 7",
        "band(6, 3)",
        "while 1:",
    ] {
        assert!(out.contains(want), "missing `{want}` in:\n{out}");
    }
    let r = Command::new(juv()).args(["run", j.to_str().unwrap()]).output().unwrap();
    assert!(r.status.success(), "run : {}", String::from_utf8_lossy(&r.stderr));
    assert_eq!(
        String::from_utf8_lossy(&r.stdout),
        "3 8 7\n2 5 12\n1\nc0\nc1\nc3\nc4\nf0\nf1\nf2\nyes\n",
        "unexpected output"
    );
}
