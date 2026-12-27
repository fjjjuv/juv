//! Builtins de pont JS (`juv ingest f.js`) : `jstype` (noms
//! JS `typeof`) and `jnum` (`Number(x)` — never errors,
//! invalid → nan).

use crate::RtValue;

/// `j*` builtin dispatch (called from `corefns`).
pub fn call_js(name: &str, args: &[RtValue]) -> Result<RtValue, String> {
    match name {
        "jstype" => jstype(args), "jnum" => jnum(args),
        "jint" => jint(args), "jpint" => jpint(args),
        "jradix" => jradix(args), "jfixed" => jfixed(args),
        "jrep1" => jrep1(args),
        "jmath" => crate::jmath::jmath(args),
        // `require("m")` non traduisible (npm/local) — erreur claire.
        "jrequire_err" => Err(crate::terr!(
            "require(\"{}\"): npm/local module without juv equivalent — use `import x from \"./x.js\"` (v0)",
            "require(\"{}\") : module npm/local sans équivalent juv — utiliser `import x from \"./x.js\"` (v0)",
            match args.first() {
                Some(RtValue::Str(s)) => s.clone(),
                _ => "?".into(),
            })),
        _ if crate::jrefns::RE_FNS.contains(&name) => {
            crate::jrefns::call_re(name, args)
        }
        _ => crate::jsmut::call_mut(name, args),
    }
}

/// `jstype(v)` → "number"/"string"/"boolean"/"object"/
/// "function"/"undefined" — the JS names, not Juv names.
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
        _ => Err(crate::terr!("jstype expects 1 arg", "jstype attend 1 arg")),
    }
}

/// `jnum(v)` — `Number(x)` JS : str→float, ""→0, bool→1/0,
/// invalid/none → nan.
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
        _ => Err(crate::terr!("jnum expects 1 arg", "jnum attend 1 arg")),
    }
}

/// `jint(v)` — float intégral → int (JS n'a qu'un type `number` :
/// `Math.floor(4.7)` prints `4`, not `4.0`).
fn jint(args: &[RtValue]) -> Result<RtValue, String> {
    match args {
        [RtValue::Int(i)] => Ok(RtValue::Int(*i)),
        [RtValue::Float(f)] => Ok(if f.fract() == 0.0 && f.is_finite() && f.abs() < 9e15 {
            RtValue::Int(*f as i64)
        } else {
            RtValue::Float(*f)
        }),
        [v] => Ok(v.clone()),
        _ => Err(crate::terr!("jint expects 1 arg", "jint attend 1 arg")),
    }
}

/// `jpint(s, base)` — JS `parseInt`: digit prefix in
/// the base (stops at 1st invalid, `±` sign), NaN if none.
fn jpint(args: &[RtValue]) -> Result<RtValue, String> {
    let [RtValue::Str(s), ..] = args else {
        return Err(crate::terr!("jpint expects (str, base?)", "jpint attend (str, base?)"));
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
        return Err(crate::terr!("jradix expects (int, base 2..36)", "jradix attend (int, base 2..36)"));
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
        _ => return Err(crate::terr!("jfixed expects (value, n?)", "jfixed attend (valeur, n?)")),
    };
    let x = match f {
        RtValue::Int(i) => *i as f64,
        RtValue::Float(x) => *x,
        _ => return Err(crate::terr!("toFixed expects a number", "toFixed attend un nombre")),
    };
    Ok(RtValue::Str(format!("{x:.n$}")))
}

/// `jrep1(s, from, to)` — JS `str.replace`: **1st** occurrence
/// only (Juv `replace` replaces all = `replaceAll`).
fn jrep1(args: &[RtValue]) -> Result<RtValue, String> {
    match args {
        [RtValue::Str(s), RtValue::Str(from), RtValue::Str(to)] => {
            Ok(RtValue::Str(s.replacen(from.as_str(), to, 1)))
        }
        _ => Err(crate::terr!("replace expects (str, from, to)", "replace attend (str, de, vers)")),
    }
}
