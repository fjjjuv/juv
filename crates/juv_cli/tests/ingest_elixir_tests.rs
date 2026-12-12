//! X1-Elixir v0 (T3-BEAM) — lexer `:a` atomes, `..`/`//` ranges,
//! `|>`/`->`/`=>`/`<-`, `#{}` interpolation, `\\` default param;
//! Pratt `=` match→Assign, `and`/`or`/`not`/`in` mots-ops ;
//! `def`/`defp` multi-clauses→`Fn`+`_pN`+gardes `when`,
//! `defmodule` aplati, `defstruct`→`Class` init, `case`/`cond`/
//! `if`/`unless` stmt+expr, `fn`→Lambda, `for`→For/Comp,
//! `try`/`rescue`/`after`→Try, `with`→walrus/`[w,…,v][-1]`,
//! `receive`→1re clause ; routages `IO`/`Enum`/`String`/`List`/
//! `Map`/`Kernel`/`Integer`/`:math` → builtins Juv.

use std::process::Command;

fn juv() -> &'static str {
    env!("CARGO_BIN_EXE_juv")
}

fn dir(tag: &str) -> std::path::PathBuf {
    let d = std::env::temp_dir()
        .join(format!("juv_ingel_{}_{}", std::process::id(), tag));
    std::fs::create_dir_all(&d).unwrap();
    d
}

/// `ingest t.exs` → contents of `t.juv` (or stderr on failure).
fn ingest(dir: &std::path::Path, src: &str) -> (i32, String, std::path::PathBuf) {
    let f = dir.join("t.exs");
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

/// `defmodule` flattened, multi-clauses+`when`, `x \\ d` default,
/// `..` included, `|>` chained, `case`+patterns→`if`, `cond`,
/// `%{…}`→dict, `String.upcase`, `for` stmt, `for…do:`→Comp.
#[test]
fn ex_v0_core() {
    let d = dir("core");
    let (code, out, j) = ingest(
        &d,
        &[
            "defmodule Math do",
            "  def fib(0), do: 0",
            "  def fib(1), do: 1",
            "  def fib(n), do: fib(n - 1) + fib(n - 2)",
            "  def double(x \\\\ 2), do: x * 2",
            "end",
            "IO.puts(Math.fib(10))",
            "IO.puts(Math.double(21))",
            "v = [1, 2, 3, 4, 5]",
            "IO.puts(Enum.sum(v))",
            "IO.puts(Enum.map(v, fn x -> x * 2 end) |> Enum.sum())",
            "r = 1..5 |> Enum.to_list() |> Enum.sum()",
            "IO.puts(r)",
            "case {1, 2} do",
            "  {0, _} -> IO.puts(\"z\")",
            "  {a, b} -> IO.puts(a + b)",
            "end",
            "cond do",
            "  1 > 2 -> IO.puts(\"non\")",
            "  true -> IO.puts(\"oui\")",
            "end",
            "m = %{name: \"x\"}",
            "IO.puts(m.name)",
            "IO.puts(String.upcase(\"abc\"))",
            "for x <- [1, 2, 3] do IO.puts(x) end",
            "sq = for x <- 1..4, do: x * x",
            "IO.puts(Enum.sum(sq))",
            "if 3 > 2 do IO.puts(\"plus\") else IO.puts(\"moins\") end",
            "def fact(n) when n <= 1, do: 1",
            "def fact(n), do: n * fact(n - 1)",
            "IO.puts(fact(5))",
        ]
        .join("\n"),
    );
    assert_eq!(code, 0, "ingest failed: {out}");
    for want in [
        "def fib(_p0):",
        "def double(x=2):",
        "fib(10)",
        "sum(v)",
        "map((lambda x: (x * 2)), v)",
        "range(1, (5 + 1))",
        "a = [1, 2][0]",
        "{\"name\": \"x\"}",
        "jget(m, \"name\")",
        "upper(\"abc\")",
        "for x in [1, 2, 3]:",
        "[(x * x) for x in range(1, (4 + 1))]",
        "def fact(_p0):",
        "(_p0 <= 1)",
        "n = _p0",
    ] {
        assert!(out.contains(want), "missing `{want}` in:\n{out}");
    }
    let r = Command::new(juv()).args(["run", j.to_str().unwrap()]).output().unwrap();
    assert!(r.status.success(), "run : {}", String::from_utf8_lossy(&r.stderr));
    assert_eq!(
        String::from_utf8_lossy(&r.stdout),
        "55\n42\n15\n30\n15\n3\noui\nx\nABC\n1\n2\n3\n30\nplus\n120\n",
        "unexpected output"
    );
}

/// `unless`→`not`, `#{}`→concat, `++`/`hd`/`tl`, `and`/`or`/`not`,
/// `in`, `Map.*`/`String.*`, `with`→walrus, `try`/`rescue`,
/// `defstruct`→`Class`, `&f/N`→lambda, `div`/`rem`/`abs`/`is_even`,
/// `:math.sqrt`.
#[test]
fn ex_v0_items() {
    let d = dir("items");
    let (code, out, j) = ingest(
        &d,
        &[
            "x = 10",
            "unless x > 5 do IO.puts(\"small\") else IO.puts(\"big\") end",
            "s = \"a#{x}b\"",
            "IO.puts(s)",
            "l = [1, 2] ++ [3, 4]",
            "IO.puts(hd(l))",
            "IO.puts(Enum.sum(tl(l)))",
            "a = true and false",
            "IO.puts(a or true)",
            "IO.puts(not a)",
            "IO.puts(3 in l)",
            "m2 = %{a: 1, b: 2}",
            "IO.puts(Map.get(m2, :b))",
            "IO.puts(Map.has_key?(m2, :a))",
            "IO.puts(String.contains?(\"abc\", \"b\"))",
            "r2 = with x2 <- 5, y2 <- x2 * 2 do x2 + y2 end",
            "IO.puts(r2)",
            "try do raise \"boom\" rescue _e -> IO.puts(\"missed\") end",
            "defmodule P do defstruct [x, y] end",
            "def sq2(n) when n > 0, do: n * n",
            "def sq2(_), do: 0",
            "IO.puts(sq2(4))",
            "cap = &IO.puts/1",
            "IO.puts(div(7, 2))",
            "IO.puts(rem(7, 2))",
            "IO.puts(abs(-3))",
            "IO.puts(Integer.is_even(4))",
            "IO.puts(:math.sqrt(16.0))",
        ]
        .join("\n"),
    );
    assert_eq!(code, 0, "ingest failed: {out}");
    for want in [
        "if (not (x > 5)):",
        "str(str(x))",
        "__walrus(\"x2\", 5)",
        "try:",
        "except:",
        "class _s:",
        "(lambda _a0: print(_a0))",
        "sqrt(16)",
        "(_p0 > 0)",
    ] {
        assert!(out.contains(want), "missing `{want}` in:\n{out}");
    }
    let r = Command::new(juv()).args(["run", j.to_str().unwrap()]).output().unwrap();
    assert!(r.status.success(), "run : {}", String::from_utf8_lossy(&r.stderr));
    assert_eq!(
        String::from_utf8_lossy(&r.stdout),
        "big\na10b\n1\n9\ntrue\ntrue\ntrue\n2\ntrue\ntrue\n15\nmissed\n16\n3\n1\n3\ntrue\n4.0\n",
        "unexpected output"
    );
}
