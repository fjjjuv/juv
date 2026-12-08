//! Émissions rares de `juv ingest`, suite de `pyexpr2` :
//! `f"…{e}…"` (quotes alternées par profondeur) et dict
//! `{k: v, …spread}` → `dmerge`.

use super::pyexpr::{arr, expr, get, s, tag};
use juv_eval::json_parse::Json;
use std::cell::Cell;

thread_local! {
    /// Profondeur des f-strings en cours d'émission (alternance
    /// des quotes pour les gabarits imbriqués).
    static FD: Cell<u32> = const { Cell::new(0) };
}

/// `f"…{e}…"` — alterne `f"`/`f'` par profondeur (gabarit
/// imbriqué `${`in-${x}`}` ou `f"a{f'b'}"` Python) et rééchappe
/// `\\`/`\n`/`\r`/`\t`/quote (le saut de ligne brut des gabarits
/// multilignes n'est pas lisible dans un `f"…"`).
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

/// `{k: v}` ; une clé `null` = spread `{...o}` (JS/Python `**o`) →
/// morceaux `dmerge({litt}, o, {litt}, …)` — dict frais fusionné.
pub fn dict(j: &Json) -> Result<String, String> {
    let (ks, vs) = (arr(j, "ks"), arr(j, "vs"));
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

/// `or`/`and` Juv → bool ; Python/JS → valeur. `a or b` ≡
/// `(a if a else b)`, `a and b` ≡ `(b if a else a)` — replié à droite.
pub fn boolop(j: &Json) -> Result<String, String> {
    let or = s(j, "op") == "Or";
    let ps: Result<Vec<String>, String> = arr(j, "vals").iter().map(expr).collect();
    let mut it = ps?.into_iter().rev();
    let Some(mut acc) = it.next() else { return Err("BoolOp vide".into()) };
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
