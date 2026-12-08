//! X1-Lua v0 — lexer (`--`/`--[[ ]]`, `..`, `~=`, `…`),
//! parseur (`local`/`function`/`t.f`/`t:m`/`if`/`while`/`for`
//! num+`pairs`/`repeat`/`do`), tables `{}`→Dict / `{…}`→List,
//! `lget`/`lset` 1-base, `t.k`→`jget`, `t:m`→self, `..`→str+,
//! `and/or`→IfExp, `ipairs` 1-base, `a,b=e` multi-assign.

use std::process::Command;

fn juv() -> &'static str {
    env!("CARGO_BIN_EXE_juv")
}

fn dir(tag: &str) -> std::path::PathBuf {
    let d = std::env::temp_dir()
        .join(format!("juv_inglua_{}_{}", std::process::id(), tag));
    std::fs::create_dir_all(&d).unwrap();
    d
}

/// `ingest t.lua` → contenu de `t.juv` (ou stderr si échec).
fn ingest(dir: &std::path::Path, src: &str) -> (i32, String, std::path::PathBuf) {
    let f = dir.join("t.lua");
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

/// Tables `{}`→Dict/`{1,2}`→List, `lget`/`lset` 1-base, `t.k`,
/// `t:m` (self), `t.f`, `do`, `ipairs` 1-base, `..`, `local fn`,
/// multi-assign trous → none, `and/or`/`~=`/`==`.
#[test]
fn lua_v0_tables_fns_ops() {
    let d = dir("tbl");
    let (code, out, j) = ingest(
        &d,
        "local h = {}\n\
         h.x = 7\n\
         h[\"y\"] = 8\n\
         print(h.x, h[\"y\"])\n\
         h[5] = 50\n\
         print(h[5])\n\
         local arr = {1, 2}\n\
         arr[3] = 3\n\
         print(arr[3], #arr)\n\
         local T = {v = 10}\n\
         function T:get() return self.v end\n\
         print(T:get())\n\
         local mt = {}\n\
         function mt.sq(n) return n ^ 2 end\n\
         print(mt.sq(4))\n\
         do local z = 5 print(z) end\n\
         for i, v in ipairs(arr) do print(\"i\", i, v) end\n\
         local s2 = \"x=\" .. 1+2\n\
         print(s2)\n\
         print(1 .. \"\")\n\
         local function fib(n) if n < 2 then return n end return fib(n-1) + fib(n-2) end\n\
         print(fib(10))\n\
         a, b = 1\n\
         print(a, b)\n\
         print(1 < 2 and \"yes\" or \"no\", nil == nil, \"a\" ~= \"b\")\n",
    );
    assert_eq!(code, 0, "ingest échoue : {out}");
    for want in [
        "lset(h, \"y\", 8)",
        "lget(arr, 3)",
        "def get(self):",
        "jset(mt, \"sq\", sq)",
        "enumerate(arr)",
        "def fib(n):",
    ] {
        assert!(out.contains(want), "manque `{want}` dans :\n{out}");
    }
    let r = Command::new(juv()).args(["run", j.to_str().unwrap()]).output().unwrap();
    assert!(r.status.success(), "run : {}", String::from_utf8_lossy(&r.stderr));
    assert_eq!(
        String::from_utf8_lossy(&r.stdout),
        "7 8\n50\n3 3\n10\n16\n5\ni 1 1\ni 2 2\ni 3 3\nx=3\n1\n55\n\
         1 none\nyes true true\n",
        "sortie inattendue"
    );
}

/// Arith/concat, `if`/`elseif`/`else`, `while`, `for` numérique
/// (montant+descendant+pas), `repeat until`, `break`, `pairs`.
#[test]
fn lua_v0_ctrl_loops() {
    let d = dir("ctl");
    let (code, out, j) = ingest(
        &d,
        "-- commentaire ligne\n\
         --[[ commentaire\n\
         bloc ]]\n\
         local x = 2 + 3 * 4 - 10 / 2\n\
         local s = \"ab\" .. 5\n\
         print(x, s)\n\
         if x > 10 then print(\"big\") elseif x > 5 then print(\"mid\") else print(\"low\") end\n\
         local i = 1\n\
         while i <= 3 do print(i) i = i + 1 end\n\
         for k = 1, 3 do print(\"k\", k) end\n\
         for k = 10, 0, -5 do print(\"s\", k) end\n\
         local r = 0\n\
         repeat r = r + 7 until r > 20\n\
         print(r)\n\
         for k = 1, 5 do if k == 3 then break end print(\"b\", k) end\n\
         local d = {k1 = 10, k2 = 20}\n\
         for k, v in pairs(d) do print(\"kv\", k, v) end\n\
         print(-2^2, 2^10)\n",
    );
    assert_eq!(code, 0, "ingest échoue : {out}");
    for want in [
        "while (i <= 3):",
        "for k in range(",
        "items(d)",
        "while true:",
    ] {
        assert!(out.contains(want), "manque `{want}` dans :\n{out}");
    }
    let r = Command::new(juv()).args(["run", j.to_str().unwrap()]).output().unwrap();
    assert!(r.status.success(), "run : {}", String::from_utf8_lossy(&r.stderr));
    assert_eq!(
        String::from_utf8_lossy(&r.stdout),
        "9.0 ab5\nmid\n1\n2\n3\nk 1\nk 2\nk 3\ns 10\ns 5\ns 0\n21\n\
         b 1\nb 2\nkv k1 10\nkv k2 20\n-4 1024\n",
        "sortie inattendue"
    );
}
