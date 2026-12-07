//! Builtins de pont JS (`juv ingest f.js`) : `jstype` (noms
//! `typeof` JS) et `jnum` (`Number(x)` — jamais d'erreur,
//! invalide → nan).

use crate::RtValue;

/// Dispatch des builtins `j*` (appelés depuis `corefns`).
pub fn call_js(name: &str, args: &[RtValue]) -> Result<RtValue, String> {
    match name {
        "jstype" => jstype(args), "jnum" => jnum(args),
        "jint" => jint(args), "jpint" => jpint(args),
        "jradix" => jradix(args), "jfixed" => jfixed(args),
        "jrep1" => jrep1(args),
        "jmath" => crate::jmath::jmath(args),
        _ if crate::jrefns::RE_FNS.contains(&name) => {
            crate::jrefns::call_re(name, args)
        }
        _ => crate::jsmut::call_mut(name, args),
    }
}

/// `jstype(v)` → "number"/"string"/"boolean"/"object"/
/// "function"/"undefined" — les noms JS, pas les noms Juv.
fn jstype(args: &[RtValue]) -> Result<RtValue, String> {
    match args {
        [v] => Ok(RtValue::Str(match v {
            RtValue::Int(_) | RtValue::Float(_) => "number",
            RtValue::Str(_) => "string",
            RtValue::Bool(_) => "boolean",
            RtValue::Func(_) | RtValue::Builtin(_) | RtValue::Closure(_) => "function",
            RtValue::None => "undefined",
            _ => "object",
        }.into())),
        _ => Err("jstype attend 1 arg".into()),
    }
}

/// `jnum(v)` — `Number(x)` JS : str→float, ""→0, bool→1/0,
/// invalide/none → nan.
fn jnum(args: &[RtValue]) -> Result<RtValue, String> {
    match args {
        [v] => Ok(RtValue::Float(match v {
            RtValue::Float(x) => *x,
            RtValue::Int(x) => *x as f64,
            RtValue::Bool(b) => if *b { 1.0 } else { 0.0 },
            RtValue::Str(s) => {
                let t = s.trim();
                if t.is_empty() { 0.0 } else { t.parse().unwrap_or(f64::NAN) }
            }
            _ => f64::NAN,
        })),
        _ => Err("jnum attend 1 arg".into()),
    }
}

/// `jint(v)` — float intégral → int (JS n'a qu'un type `number` :
/// `Math.floor(4.7)` affiche `4`, pas `4.0`).
fn jint(args: &[RtValue]) -> Result<RtValue, String> {
    match args {
        [RtValue::Int(i)] => Ok(RtValue::Int(*i)),
        [RtValue::Float(f)] => Ok(if f.fract() == 0.0 && f.is_finite() && f.abs() < 9e15 {
            RtValue::Int(*f as i64)
        } else {
            RtValue::Float(*f)
        }),
        [v] => Ok(v.clone()),
        _ => Err("jint attend 1 arg".into()),
    }
}

/// `jpint(s, base)` — `parseInt` JS : préfixe de chiffres dans
/// la base (arrêt au 1er invalide, signe `±`), NaN si aucun.
fn jpint(args: &[RtValue]) -> Result<RtValue, String> {
    let [RtValue::Str(s), ..] = args else {
        return Err("jpint attend (str, base?)".into());
    };
    let base = match args {
        [_, RtValue::Int(b)] if (2..=36).contains(b) => *b as u32,
        [_] => 10,
        _ => return Err("jpint : base 2..36".into()),
    };
    let t = s.trim();
    let (neg, t) = match t.strip_prefix('-') {
        Some(r) => (true, r),
        None => (false, t.strip_prefix('+').unwrap_or(t)),
    };
    let end = t.char_indices()
        .find(|(_, c)| c.to_digit(base).is_none())
        .map(|(i, _)| i)
        .unwrap_or(t.len());
    if end == 0 {
        return Ok(RtValue::Float(f64::NAN));
    }
    i64::from_str_radix(&t[..end], base)
        .map(|v| RtValue::Int(if neg { -v } else { v }))
        .map_err(|_| "parseInt : débordement".into())
}

/// `jradix(v, b)` — `(v).toString(base)` JS : chiffres 0-9a-z.
fn jradix(args: &[RtValue]) -> Result<RtValue, String> {
    let [RtValue::Int(n), RtValue::Int(b)] = args else {
        return Err("jradix attend (int, base 2..36)".into());
    };
    let (neg, mut u) = (*n < 0, n.unsigned_abs());
    let mut s = String::new();
    loop {
        s.push(char::from_digit((u % *b as u64) as u32, *b as u32).unwrap());
        u /= *b as u64;
        if u == 0 {
            break;
        }
    }
    if neg {
        s.push('-');
    }
    Ok(RtValue::Str(s.chars().rev().collect()))
}

/// `jfixed(v, n)` — `(v).toFixed(n)` : n décimales fixes.
fn jfixed(args: &[RtValue]) -> Result<RtValue, String> {
    let (n, f) = match args {
        [v, RtValue::Int(n)] => (*n as usize, v),
        [v] => (0, v),
        _ => return Err("jfixed attend (valeur, n?)".into()),
    };
    let x = match f {
        RtValue::Int(i) => *i as f64,
        RtValue::Float(x) => *x,
        _ => return Err("toFixed attend un nombre".into()),
    };
    Ok(RtValue::Str(format!("{x:.n$}")))
}

/// `jrep1(s, de, vers)` — `str.replace` JS : **1ʳᵉ** occurrence
/// seulement (le `replace` Juv les remplace toutes = `replaceAll`).
fn jrep1(args: &[RtValue]) -> Result<RtValue, String> {
    match args {
        [RtValue::Str(s), RtValue::Str(from), RtValue::Str(to)] => {
            Ok(RtValue::Str(s.replacen(from.as_str(), to, 1)))
        }
        _ => Err("replace attend (str, de, vers)".into()),
    }
}
