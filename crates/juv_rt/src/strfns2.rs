//! Builtins chaînes, seconde série : casse, tests, justifications.

use crate::RtValue;

pub const STR2_FNS: &[&str] = &[
    "index", "title", "zfill", "ljust", "rjust", "center",
    "isdigit", "isalpha", "isspace", "isalnum",
    "swapcase", "capitalize",
];

fn str_of(name: &str, v: &RtValue) -> Result<String, String> {
    match v {
        RtValue::Str(s) => Ok(s.clone()),
        other => Err(format!("{name} attend str, pas {}", other.type_name())),
    }
}

fn is_test(
    name: &str,
    args: &[RtValue],
    f: fn(&str) -> bool,
) -> Result<RtValue, String> {
    match args {
        [v] => Ok(RtValue::Bool(f(&str_of(name, v)?))),
        _ => Err(format!("{name} attend 1 arg, reçu {}", args.len())),
    }
}

fn justify(args: &[RtValue], mode: u8) -> Result<RtValue, String> {
    let n = match args {
        [_, RtValue::Int(n)] => *n as usize,
        [_, v] => {
            return Err(format!("largeur int attendue, pas {}", v.type_name()))
        }
        _ => {
            return Err(format!(
                "justification attend 2 args, reçu {}",
                args.len()
            ))
        }
    };
    let s = str_of("ljust/rjust/center", &args[0])?;
    let w = s.chars().count();
    if w >= n {
        return Ok(RtValue::Str(s));
    }
    let pad = n - w;
    Ok(RtValue::Str(match mode {
        0 => format!("{s}{}", " ".repeat(pad)),
        1 => format!("{}{s}", " ".repeat(pad)),
        _ => format!("{}{}{}", " ".repeat(pad / 2), s, " ".repeat(pad - pad / 2)),
    }))
}

fn swap_one(c: char) -> char {
    if c.is_uppercase() {
        c.to_lowercase().next().unwrap()
    } else {
        c.to_uppercase().next().unwrap()
    }
}

pub fn call_str2(name: &str, args: &[RtValue]) -> Result<RtValue, String> {
    match name {
        "index" => match args {
            [RtValue::Str(h), RtValue::Str(n)] => match h.find(n.as_str()) {
                Some(i) => Ok(RtValue::Int(h[..i].chars().count() as i64)),
                None => Err(format!("sous-chaîne '{n}' absente")),
            },
            [RtValue::List(l), v] => {
                let items = l.lock().unwrap();
                items
                    .iter()
                    .position(|x| x == v)
                    .map(|i| RtValue::Int(i as i64))
                    .ok_or_else(|| "élément absent".to_string())
            }
            [v, _] => Err(format!("index sur {}, pas list/str", v.type_name())),
            _ => Err(format!("index attend 2 args, reçu {}", args.len())),
        },
        "title" => match args {
            [v] => {
                let mut out = String::new();
                for w in str_of(name, v)?.split_inclusive(' ') {
                    let mut ch = w.chars();
                    if let Some(c) = ch.next() {
                        out.extend(c.to_uppercase());
                        out.extend(ch);
                    }
                }
                Ok(RtValue::Str(out))
            }
            _ => Err(format!("title attend 1 arg, reçu {}", args.len())),
        },
        "zfill" => match args {
            [v, RtValue::Int(n)] => {
                let s = str_of(name, v)?;
                let w = s.chars().count();
                let n = *n as usize;
                if w >= n {
                    Ok(RtValue::Str(s))
                } else {
                    Ok(RtValue::Str(format!("{}{s}", "0".repeat(n - w))))
                }
            }
            [_, v] => Err(format!("zfill attend int, pas {}", v.type_name())),
            _ => Err(format!("zfill attend 2 args, reçu {}", args.len())),
        },
        "ljust" => justify(args, 0),
        "rjust" => justify(args, 1),
        "center" => justify(args, 2),
        "isdigit" => is_test(name, args, |s| {
            !s.is_empty() && s.chars().all(|c| c.is_ascii_digit())
        }),
        "isalpha" => is_test(name, args, |s| {
            !s.is_empty() && s.chars().all(|c| c.is_alphabetic())
        }),
        "isspace" => is_test(name, args, |s| {
            !s.is_empty() && s.chars().all(|c| c.is_whitespace())
        }),
        "isalnum" => is_test(name, args, |s| {
            !s.is_empty() && s.chars().all(|c| c.is_alphanumeric())
        }),
        "swapcase" => match args {
            [v] => Ok(RtValue::Str(
                str_of(name, v)?.chars().map(swap_one).collect(),
            )),
            _ => Err(format!("swapcase attend 1 arg, reçu {}", args.len())),
        },
        "capitalize" => match args {
            [v] => {
                let s = str_of(name, v)?;
                let mut ch = s.chars();
                Ok(RtValue::Str(match ch.next() {
                    Some(c) => c
                        .to_uppercase()
                        .chain(ch.flat_map(|c| c.to_lowercase()))
                        .collect(),
                    None => s,
                }))
            }
            _ => Err(format!("capitalize attend 1 arg, reçu {}", args.len())),
        },
        _ => Err(format!("str2 inconnu: {name}")),
    }
}
