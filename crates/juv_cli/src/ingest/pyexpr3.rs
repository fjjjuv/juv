//! Émissions rares de `juv ingest`, suite de `pyexpr2` :
//! `f"…{e}…"` (quotes alternated by depth) and dict
//! `{k: v, …spread}` → `dmerge`.

use super::pyexpr::{arr, expr, get, s, tag};
use juv_eval::json_parse::Json;
use std::cell::Cell;

thread_local! {
    /// Depth of in-flight f-strings (alternating
    /// quotes for nested templates).
    static FD: Cell<u32> = const { Cell::new(0) };
}

/// `f"…{e}…"` — alternates `f"`/`f'` by depth (template
/// imbriqué `${`in-${x}`}` ou `f"a{f'b'}"` Python) et rééchappe
/// `\\`/`\n`/`\r`/`\t`/quote (a template's raw newline
/// isn't readable inside an `f"…"`).
pub fn fstr(j: &Json) -> Result<String, String> {
    let q = FD.with(|d| {
        let q = if d.get() % 2 == 0 { '"' } else { '\'' };
        d.set(d.get() + 1);
        q
    });
    let mut s = format!("f{q}");
    for p in arr(j, "vals") {
        match tag(p) {
            "Const" => {
                if let Some(Json::Str(t)) = get(p, "v") {
                    s += &t
                        .replace('\\', "\\\\")
                        .replace('\n', "\\n")
                        .replace('\r', "\\r")
                        .replace('\t', "\\t")
                        .replace(q, &format!("\\{q}"));
                }
            }
            "FV" => s += &format!("{{{}}}", expr(get(p, "v").unwrap())?),
            _ => {}
        }
    }
    FD.with(|d| d.set(d.get() - 1));
    Ok(s + &q.to_string())
}

/// `{k: v}`; a `null` key = spread `{...o}` (JS/Python `**o`) →
/// morceaux `dmerge({litt}, o, {litt}, …)` — dict frais fusionné.
/// N67 : clé float littérale → refus à l'ingest (Python accepte,
/// juv refuse au runtime → autant le dire tout de suite). Un float
/// entier (`1.0`) passe : juv l'écrit `1`, même clé qu'en Python.
pub fn dict(j: &Json) -> Result<String, String> {
    let (ks, vs) = (arr(j, "ks"), arr(j, "vs"));
    for k in ks {
        if tag(k) == "Const" {
            if let Some(Json::Num(n)) = get(k, "v") {
                if n.fract() != 0.0 {
                    return Err(juv_rt::terr!(
                        "ingest: float dict key unsupported (v0) — juv dicts take hashable keys (int/str/bool)",
                        "ingest : clé de dict float non supportée (v0) — clés hachables juv : int/str/bool"));
                }
            }
        }
    }
    if !ks.iter().any(|k| matches!(k, Json::Null)) {
        let mut ps = Vec::new();
        for (k, v) in ks.iter().zip(vs) {
            ps.push(format!("{}: {}", expr(k)?, expr(v)?));
        }
        return Ok(format!("{{{}}}", ps.join(", ")));
    }
    let (mut chunks, mut lit) = (vec![], vec![]);
    for (k, v) in ks.iter().zip(vs) {
        if matches!(k, Json::Null) {
            if !lit.is_empty() {
                chunks.push(format!("{{{}}}", lit.join(", ")));
                lit.clear();
            }
            chunks.push(expr(v)?);
        } else {
            lit.push(format!("{}: {}", expr(k)?, expr(v)?));
        }
    }
    if !lit.is_empty() {
        chunks.push(format!("{{{}}}", lit.join(", ")));
    }
    Ok(format!("dmerge({})", chunks.join(", ")))
}

/// Juv `or`/`and` → bool; Python/JS → value. `a or b` ≡
/// `(a if a else b)`, `a and b` ≡ `(b if a else a)` — right-folded.
pub fn boolop(j: &Json) -> Result<String, String> {
    let or = s(j, "op") == "Or";
    let ps: Result<Vec<String>, String> = arr(j, "vals").iter().map(expr).collect();
    let mut it = ps?.into_iter().rev();
    let Some(mut acc) = it.next() else { return Err(juv_rt::terr!("BoolOp empty", "BoolOp vide")) };
    for v in it {
        // `v`를 조건 자리에 직접 두면 `v`가 if-exp일 때 Juv
        // 파서가 꼬인다 → `not`으로 감싼다 (의미 동일).
        acc = if or {
            format!("({acc} if not ({v}) else {v})")
        } else {
            format!("({acc} if not (not ({v})) else {v})")
        };
    }
    Ok(acc)
}
