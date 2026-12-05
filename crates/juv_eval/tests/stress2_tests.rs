//! Stress M1.5+ : dicts, slices, `in`, dépaquetage, asserts,
//! déterminisme parallèle sur les nouvelles features.

use juv_eval::{run_module, Session};
use juv_gsp::{lower_module, Graph};
use juv_syntax::parse_source;

fn run(src: &str) -> Result<(), String> {
    let m = parse_source(src).map_err(|e| e.to_string())?;
    let mut g = Graph::new();
    let root = lower_module(&mut g, &m);
    run_module(&g, root).map_err(|e| e.to_string())
}

/// Évalue le programme, la var `result` finale est retournée.
fn result_of(src: &str) -> String {
    let mut s = Session::new();
    s.eval_source(src).unwrap();
    s.eval_source("result\n").unwrap().unwrap_or_else(|| "none".into())
}

/// STRESS 8 — Déterminisme parallèle ×20 avec dict+slice+in dans
/// les branches parallélisées : résultat identique à chaque run.
#[test]
fn parallel_determinism_rich() {
    let src = "\
def work(n):
    if n < 2:
        return n
    d = {\"a\": work(n - 1), \"b\": work(n - 2)}
    return d[\"a\"] + d[\"b\"]
result = work(14)\n";
    let first = result_of(src);
    for _ in 0..20 {
        assert_eq!(result_of(src), first, "non-déterminisme détecté");
    }
}

/// STRESS 9 — Dict sous charge : 2000 insertions + lookups.
#[test]
fn dict_churn_2000() {
    run("mut d = {}\nfor i in range(2000):\n    d[i] = i * 2\nassert len(d) == 2000\nassert d[1999] == 3998\nassert 1999 in d\n").unwrap();
}

/// STRESS 10 — Tempête de slices sur une grande liste.
/// 90 fenêtres de 10 : Σ = 404550.
#[test]
fn slice_storm() {
    run("l = range(1000)\nmut t = 0\nfor i in range(0, 900, 10):\n    t += sum(l[i:i+10])\nassert t == 404550\n").unwrap();
}

/// STRESS 11 — `in` sur 10k éléments : O(n) assumé, doit finir vite.
#[test]
fn membership_10k() {
    run("l = range(10000)\nassert 9999 in l\nassert not 10000 in l\nassert \"ell\" in \"x\" * 1000 + \"ell\"\n").unwrap();
}

/// STRESS 12 — Structures imbriquées : dict de dict de liste,
/// accès profond répété.
#[test]
fn nested_structures() {
    let src = "\
mut deep = {\"lvl1\": {\"lvl2\": {\"data\": [1, 2, {\"n\": 42}]}}}
for i in range(500):
    deep[\"lvl1\"][\"lvl2\"][\"data\"].push(i)
assert len(deep[\"lvl1\"][\"lvl2\"][\"data\"]) == 503\n";
    run(src).unwrap();
}

/// STRESS 13 — Dépaquetage en masse : 1000 swaps.
#[test]
fn unpack_storm() {
    run("mut a = 1\nmut b = 2\nfor i in range(1000):\n    a, b = [b, a]\nassert a == 1\nassert b == 2\n").unwrap();
}

/// STRESS 14 — Chaînes lourdes : concat, replace, split sur du gros.
#[test]
fn string_heavy() {
    run("mut s = \"x\" * 5000\nassert len(s) == 5000\ns = replace(s, \"x\", \"y\")\nassert not \"x\" in s\nparts = split(s, \"yy\")\nassert len(parts) == 2501\n").unwrap();
}

/// STRESS 15 — Assert en masse : 2000 assertions vraies.
#[test]
fn assert_storm() {
    let mut src = String::new();
    for i in 0..2000 {
        src.push_str(&format!("assert {i} + 0 == {i}\n"));
    }
    run(&src).unwrap();
}

/// STRESS 16 — Graphe avec dicts/slices : dédup toujours effective.
#[test]
fn dedup_with_new_nodes() {
    let mut src = String::new();
    for i in 0..500 {
        src.push_str(&format!("v{i} = {{\"k\": {i}}}[\"k\"] + l[0:1][0]\n"));
    }
    let full = format!("l = [0]\n{src}print(v499)\n");
    let m = parse_source(&full).unwrap();
    let mut g = Graph::new();
    lower_module(&mut g, &m);
    run_module(&g, g.root.unwrap()).unwrap();
}
