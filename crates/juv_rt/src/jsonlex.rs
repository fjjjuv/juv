//! Curseur du parser JSON (`jsonfns`) : blancs, ponctuation,
//! littéraux, chaînes (escapes `\n`/`\uXXXX`), nombres.

use crate::RtValue;

/// Curseur de lecture sur les octets du texte JSON.
pub(crate) struct J<'a> {
    pub b: &'a [u8],
    pub i: usize,
}

impl J<'_> {
    pub fn ws(&mut self) {
        while self.b.get(self.i).is_some_and(|c| c.is_ascii_whitespace()) {
            self.i += 1;
        }
    }

    /// Consomme `c` (blancs ignorés avant) ou erreur.
    pub fn at(&mut self, c: u8) -> Result<(), String> {
        self.ws();
        if self.b.get(self.i) == Some(&c) {
            self.i += 1;
            Ok(())
        } else {
            Err(format!("JSON.parse : `{}` attendu", c as char))
        }
    }

    /// `true`/`false`/`null` — `w` est le mot attendu.
    pub fn lit(&mut self, w: &str, v: RtValue) -> Result<RtValue, String> {
        if self.b[self.i..].starts_with(w.as_bytes()) {
            self.i += w.len();
            Ok(v)
        } else {
            Err(format!("JSON.parse : `{w}` attendu"))
        }
    }

    /// `"…"` — gère les escapes JSON (`\"` `\\` `\/` `\n` `\uXXXX`).
    pub fn string(&mut self) -> Result<String, String> {
        self.ws();
        self.at(b'"')?;
        let mut s = String::new();
        loop {
            match *self.b.get(self.i).ok_or("JSON.parse : chaîne non fermée")? {
                b'"' => {
                    self.i += 1;
                    return Ok(s);
                }
                b'\\' => {
                    self.i += 1;
                    let e = *self.b.get(self.i).ok_or("JSON.parse : escape tronqué")?;
                    self.i += 1;
                    s.push(match e {
                        b'n' => '\n', b't' => '\t', b'r' => '\r',
                        b'b' => '\u{8}', b'f' => '\u{c}',
                        b'u' => {
                            let h = self.b.get(self.i..self.i + 4)
                                .ok_or("JSON.parse : \\u tronqué")?;
                            self.i += 4;
                            let c = u32::from_str_radix(
                                std::str::from_utf8(h).unwrap_or("0"), 16)
                                .map_err(|_| "JSON.parse : \\u invalide")?;
                            char::from_u32(c).unwrap_or('?')
                        }
                        c => c as char,
                    });
                }
                c => {
                    s.push(c as char);
                    self.i += 1;
                }
            }
        }
    }

    /// Nombre JSON → `Int` si intégral, sinon `Float`.
    pub fn num(&mut self) -> Result<RtValue, String> {
        let st = self.i;
        while self.b.get(self.i).is_some_and(|c| {
            c.is_ascii_digit()
                || matches!(c, b'-' | b'+' | b'.' | b'e' | b'E')
        }) {
            self.i += 1;
        }
        let t = std::str::from_utf8(&self.b[st..self.i]).map_err(|_| "JSON.parse")?;
        if t.is_empty() {
            return Err("JSON.parse : valeur attendue".into());
        }
        t.parse::<i64>()
            .map(RtValue::Int)
            .or_else(|_| t.parse::<f64>().map(RtValue::Float))
            .map_err(|_| format!("JSON.parse : nombre `{t}` invalide"))
    }
}
