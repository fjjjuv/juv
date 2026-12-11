//! Home-grown CSV (DX.1) — `csv_read`/`csv_write`: no crates,
//! guillemets `"…"`, `""` = guillemet littéral, CRLF acceptés.

use crate::RtValue;

pub const CSV_FNS: &[&str] = &["csv_read", "csv_write"];

fn delim(args: &[RtValue], i: usize) -> Result<u8, String> {
    match args.get(i) {
        None => Ok(b','),
        Some(RtValue::Str(s)) if s.len() == 1 => Ok(s.as_bytes()[0]),
        Some(v) => Err(crate::terr!("delimiter 1 character, not {}", "délimiteur 1 caractère, pas {}", v.type_name())),
    }
}

/// One CSV line → fields (handles `"a,"b"`).
fn row(line: &str, d: u8) -> Vec<String> {
    let (mut out, mut cur, mut q) = (Vec::new(), String::new(), false);
    let mut it = line.as_bytes().iter().peekable();
    while let Some(&c) = it.next() {
        match c {
            b'"' if q && it.peek() == Some(&&b'"') => {
                cur.push('"');
                it.next();
            }
            b'"' => q = !q,
            c if c == d && !q => {
                out.push(std::mem::take(&mut cur));
            }
            _ => cur.push(c as char),
        }
    }
    out.push(cur);
    out
}

fn esc(s: &str, d: u8) -> String {
    if s.contains(d as char) || s.contains('"') || s.contains('\n') {
        format!("\"{}\"", s.replace('"', "\"\""))
    } else {
        s.to_string()
    }
}

fn cell(v: &RtValue) -> String {
    match v {
        RtValue::None => String::new(),
        other => format!("{other}"),
    }
}

pub fn call_csv(name: &str, args: &[RtValue]) -> Result<RtValue, String> {
    match name {
        "csv_read" => match args {
            [RtValue::Str(p), ..] => {
                let d = delim(args, 1)?;
                let s = std::fs::read_to_string(p)
                    .map_err(|e| format!("csv_read({p}): {e}"))?;
                let rows = s
                    .lines()
                    .filter(|l| !l.is_empty())
                    .map(|l| RtValue::list(row(l, d).into_iter().map(RtValue::Str).collect()))
                    .collect();
                Ok(RtValue::list(rows))
            }
            [v] => Err(crate::terr!("csv_read expects str, not {}", "csv_read attend str, pas {}", v.type_name())),
            _ => Err(crate::terr!("csv_read expects 1-2 args, got {}", "csv_read attend 1-2 args, reçu {}", args.len())),
        },
        "csv_write" => match args {
            [RtValue::Str(p), RtValue::List(rows), ..] => {
                let d = delim(args, 2)?;
                let mut out = String::new();
                for r in rows.lock().unwrap().iter() {
                    let RtValue::List(cells) = r else {
                        return Err(crate::terr!("csv_write expects list<list>", "csv_write attend list<list>"));
                    };
                    let line: Vec<String> =
                        cells.lock().unwrap().iter().map(|c| esc(&cell(c), d)).collect();
                    out.push_str(&line.join(&(d as char).to_string()));
                    out.push('\n');
                }
                std::fs::write(p, out).map(|_| RtValue::None).map_err(|e| format!("csv_write({p}): {e}"))
            }
            [_, v] => Err(crate::terr!("csv_write expects (str, list), got {}", "csv_write attend (str, list), reçu {}", v.type_name())),
            _ => Err(crate::terr!("csv_write expects 2-3 args, got {}", "csv_write attend 2-3 args, reçu {}", args.len())),
        },
        _ => Err(crate::terr!("unknown csv: {name}", "csv inconnu: {name}")),
    }
}
