//! Builtins de mutation JS (`juv ingest f.js`) : `jshift`,
//! `junshift`, `jsplice`, `jfill`, `jlindex` — sémantique JS
//! (mutation en place + valeur de retour JS), pas Python.

use crate::rt_value::JuvList;
use crate::RtValue;

/// Dispatch des `j*` mutants (depuis `jsfns::call_js`).
pub fn call_mut(name: &str, args: &[RtValue]) -> Result<RtValue, String> {
    match name {
        "jshift" => jshift(args),
        "junshift" => junshift(args),
        "jsplice" => jsplice(args),
        "jfill" => jfill(args),
        "jlindex" => jlindex(args),
        "jrest" => jrest(args),
        "jseq" => Ok(args.last().cloned().unwrap_or(RtValue::None)),
        "jtype" => match args {
            // `type` natif rend la classe d'un objet — `jtype`
            // rend le type brut ("object"/"dict") pour le test
            // dict-vs-objet des assignations `o.k = v`.
            [v] => Ok(RtValue::Str(v.type_name().into())),
            _ => Err("jtype attend 1 arg".into()),
        },
        _ => Err(format!("builtin js inconnu : {name}")),
    }
}

fn list_of(args: &[RtValue]) -> Result<JuvList, String> {
    match args.first() {
        Some(RtValue::List(l)) => Ok(l.clone()),
        Some(v) => Err(format!("attendu list, reçu {}", v.type_name())),
        None => Err("list attendue".into()),
    }
}

/// `jshift(l)` — retire et rend le 1er élément (vide → none).
fn jshift(args: &[RtValue]) -> Result<RtValue, String> {
    let l = list_of(args)?;
    let mut items = l.lock().unwrap();
    Ok(if items.is_empty() { RtValue::None } else { items.remove(0) })
}

/// `junshift(l, v…)` — insère v… en tête, rend la nouvelle taille.
fn junshift(args: &[RtValue]) -> Result<RtValue, String> {
    let l = list_of(args)?;
    let mut items = l.lock().unwrap();
    for (i, v) in args[1..].iter().enumerate() {
        items.insert(i, v.clone());
    }
    Ok(RtValue::Int(items.len() as i64))
}

/// Index JS borné : négatif ajusté `i+n`, clamp `0..=n`.
fn jidx(v: Option<&RtValue>, n: i64, def: i64) -> Result<usize, String> {
    match v {
        None => Ok(def.max(0) as usize),
        Some(RtValue::Int(i)) => Ok(if *i < 0 {
            (i + n).max(0) as usize
        } else {
            (*i).min(n) as usize
        }),
        Some(v) => Err(format!("index int attendu, reçu {}", v.type_name())),
    }
}

/// `jsplice(l, st, dc?, v…)` — retire `dc` éléments à `st`
/// (absent → jusqu'à la fin), insère `v…`, rend la liste retirée.
fn jsplice(args: &[RtValue]) -> Result<RtValue, String> {
    let l = list_of(args)?;
    let mut items = l.lock().unwrap();
    let n = items.len() as i64;
    let st = jidx(args.get(1), n, n)?;
    let dc = match args.get(2) {
        Some(RtValue::Int(d)) => (*d).clamp(0, n - st as i64) as usize,
        Some(v) => return Err(format!("splice : count int, reçu {}", v.type_name())),
        None => n as usize - st,
    };
    let mut tail = items.split_off(st);
    let removed: Vec<RtValue> =
        tail.drain(..dc.min(tail.len())).collect();
    items.extend(args.iter().skip(3).cloned());
    items.extend(tail);
    Ok(RtValue::list(removed))
}

/// `jfill(l, v, st?, en?)` — remplit en place `v`, rend `l`.
fn jfill(args: &[RtValue]) -> Result<RtValue, String> {
    let l = list_of(args)?;
    let v = args.get(1).cloned().unwrap_or(RtValue::None);
    let mut items = l.lock().unwrap();
    let n = items.len() as i64;
    let st = jidx(args.get(2), n, 0)?;
    let en = jidx(args.get(3), n, n)?;
    for x in items.iter_mut().take(en).skip(st) {
        *x = v.clone();
    }
    drop(items);
    Ok(RtValue::List(l))
}

/// `jlindex(x, v)` — dernier index de `v` (list ou str), -1 sinon.
fn jlindex(args: &[RtValue]) -> Result<RtValue, String> {
    let [x, v, ..] = args else {
        return Err("jlindex attend (x, v)".into());
    };
    let i = match x {
        RtValue::List(l) => {
            l.lock().unwrap().iter().rposition(|e| e == v).map(|i| i as i64)
        }
        RtValue::Str(s) => match v {
            RtValue::Str(sub) => s
                .rfind(sub.as_str())
                .map(|i| s[..i].chars().count() as i64),
            _ => None,
        },
        _ => {
            return Err(format!(
                "jlindex : list/str attendu, reçu {}",
                x.type_name()
            ))
        }
    };
    Ok(RtValue::Int(i.unwrap_or(-1)))
}

/// `jrest(d, ks)` — copie de `d` sans les clés `ks` — rest
/// `let {a, ...r} = o` (JS : r = les autres clés propres).
fn jrest(args: &[RtValue]) -> Result<RtValue, String> {
    let (d, ks) = match args {
        [RtValue::Dict(d), RtValue::List(ks)] => (d, ks),
        [a, ..] => {
            return Err(format!("jrest : dict attendu, reçu {}", a.type_name()))
        }
        _ => return Err("jrest attend (dict, clés)".into()),
    };
    let skip: Vec<crate::RtKey> =
        ks.lock().unwrap().iter().filter_map(|k| crate::RtKey::of(k).ok()).collect();
    let out = d
        .lock()
        .unwrap()
        .iter()
        .filter(|(k, _)| !skip.contains(k))
        .map(|(k, v)| (k.clone(), v.clone()))
        .collect();
    Ok(RtValue::dict(out))
}
