//! Parseur JSON minimal zéro-dépendance (résultats du pont Python
//! M7) — `from_json` → `Json`, then conversion to `Value` by
//! the declared `-> ty` (in `pybridge.rs`).

use std::collections::BTreeMap;

/// Intermediate JSON value (a number may target `-> int` or
/// `-> float` — the kind can't be decided while reading).
#[derive(Debug, Clone)]
pub enum Json {
    Null,
    Bool(bool),
    Num(f64),
    Str(String),
    Arr(Vec<Json>),
    Obj(BTreeMap<String, Json>),
}

/// Parses a complete JSON document (one value + trailing space).
pub fn from_json(src: &str) -> Result<Json, String> {
    let mut p = P { b: src.as_bytes(), i: 0 };
    p.ws();
    let v = p.val()?;
    p.ws();
    if p.i != p.b.len() {
        return Err(juv_rt::terr!("JSON: trailing data", "JSON : données en trop"));
    }
    Ok(v)
}

struct P<'a> {
    b: &'a [u8],
    i: usize,
}

impl P<'_> {
    fn ws(&mut self) {
        while matches!(self.b.get(self.i), Some(b' ' | b'\t' | b'\n' | b'\r')) {
            self.i += 1;
        }
    }

    fn val(&mut self) -> Result<Json, String> {
        match self.b.get(self.i) {
            Some(b'n') => self.lit("null", Json::Null),
            Some(b't') => self.lit("true", Json::Bool(true)),
            Some(b'f') => self.lit("false", Json::Bool(false)),
            // Python's `json.loads` produces NaN/Infinity — we read
            Some(b'N') => self.lit("NaN", Json::Num(f64::NAN)),
            Some(b'I') => self.lit("Infinity", Json::Num(f64::INFINITY)),
            Some(b'-') if self.b.get(self.i + 1) == Some(&b'I') => {
                self.lit("-Infinity", Json::Num(f64::NEG_INFINITY))
            }
            Some(b'"') => Ok(Json::Str(self.string()?)),
            Some(b'[') => self.coll(b'[', b']'),
            Some(b'{') => self.coll(b'{', b'}'),
            Some(_) => self.num(),
            None => Err(juv_rt::terr!("JSON: unexpected end", "JSON : fin inattendue")),
        }
    }

    fn lit(&mut self, s: &str, v: Json) -> Result<Json, String> {
        if self.b[self.i..].starts_with(s.as_bytes()) {
            self.i += s.len();
            Ok(v)
        } else {
            Err(juv_rt::terr!("JSON: invalid literal (expected {s})", "JSON : littéral invalide (attendu {s})"))
        }
    }

    fn num(&mut self) -> Result<Json, String> {
        let st = self.i;
        while matches!(
            self.b.get(self.i),
            Some(b'0'..=b'9' | b'-' | b'+' | b'.' | b'e' | b'E')
        ) {
            self.i += 1;
        }
        std::str::from_utf8(&self.b[st..self.i])
            .ok()
            .and_then(|s| s.parse::<f64>().ok())
            .map(Json::Num)
            .ok_or_else(|| juv_rt::terr!("JSON: invalid number", "JSON : nombre invalide"))
    }

    fn string(&mut self) -> Result<String, String> {
        self.i += 1; // '"'
        let mut s = String::new();
        loop {
            match self.b.get(self.i) {
                None => return Err(juv_rt::terr!("JSON: unterminated string", "JSON : chaîne non terminée")),
                Some(b'"') => {
                    self.i += 1;
                    return Ok(s);
                }
                Some(b'\\') => {
                    self.i += 1;
                    match self.b.get(self.i) {
                        Some(b'u') => {
                            let h = self
                                .b
                                .get(self.i + 1..self.i + 5)
                                .ok_or("JSON : \\u tronqué")?;
                            let hex = std::str::from_utf8(h).map_err(|_| "JSON : \\u")?;
                            let c = u16::from_str_radix(hex, 16)
                                .map_err(|_| juv_rt::terr!("JSON: invalid \\u", "JSON : \\u invalide"))?;
                            s.push(char::from_u32(c as u32).unwrap_or('\u{fffd}'));
                            self.i += 4;
                        }
                        Some(&c) => {
                            s.push(match c {
                                b'n' => '\n',
                                b't' => '\t',
                                b'r' => '\r',
                                b'b' => '\u{8}',
                                b'f' => '\u{c}',
                                _ => c as char,
                            });
                        }
                        None => return Err("JSON : échappement tronqué".into()),
                    }
                    self.i += 1;
                }
                Some(&c) if c < 0x80 => {
                    s.push(c as char);
                    self.i += 1;
                }
                Some(_) => {
                    // UTF-8 multi-octets : avancer d'un char complet
                    let rest = std::str::from_utf8(&self.b[self.i..])
                        .map_err(|_| juv_rt::terr!("JSON: invalid utf8", "JSON : utf8 invalide"))?;
                    let c = rest.chars().next().unwrap();
                    s.push(c);
                    self.i += c.len_utf8();
                }
            }
        }
    }

}

mod json_coll;
