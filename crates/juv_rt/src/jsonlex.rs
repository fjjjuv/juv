//! Curseur du parser JSON (`jsonfns`) : blancs, ponctuation,
//! literals, strings (`\n`/`\uXXXX` escapes), numbers.

use crate::RtValue;

/// Read cursor over the JSON text bytes.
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

    /// Consumes `c` (whitespace skipped before) or error.
    pub fn at(&mut self, c: u8) -> Result<(), String> {
        self.ws();
        if self.b.get(self.i) == Some(&c) {
            self.i += 1;
            Ok(())
        } else {
            Err(crate::terr!("JSON.parse: `{}` expected", "JSON.parse : `{}` attendu", c as char))
        }
    }

    /// `true`/`false`/`null` — `w` is the expected word.
    pub fn lit(&mut self, w: &str, v: RtValue) -> Result<RtValue, String> {
        if self.b[self.i..].starts_with(w.as_bytes()) {
            self.i += w.len();
            Ok(v)
        } else {
            Err(crate::terr!("JSON.parse: `{w}` expected", "JSON.parse : `{w}` attendu"))
        }
    }

    /// `"…"` — handles JSON escapes (`\"` `\\` `\/` `\n` `\uXXXX`).
    pub fn string(&mut self) -> Result<String, String> {
        self.ws();
        self.at(b'"')?;
        let mut s = String::new();
        loop {
            match *self.b.get(self.i).ok_or(crate::terr!("JSON.parse: unclosed string", "JSON.parse : chaîne non fermée"))? {
                b'"' => {
                    self.i += 1;
                    return Ok(s);
                }
                b'\\' => {
                    self.i += 1;
                    let e = *self.b.get(self.i).ok_or(crate::terr!("JSON.parse: truncated escape", "JSON.parse : escape tronqué"))?;
                    self.i += 1;
                    s.push(match e {
                        b'n' => '\n', b't' => '\t', b'r' => '\r',
                        b'b' => '\u{8}', b'f' => '\u{c}',
                        b'u' => {
                            let h = self.b.get(self.i..self.i + 4)
                                .ok_or(crate::terr!("JSON.parse: truncated \\u", "JSON.parse : \\u tronqué"))?;
                            self.i += 4;
                            let c = u32::from_str_radix(
                                std::str::from_utf8(h).unwrap_or("0"), 16)
                                .map_err(|_| crate::terr!("JSON.parse: invalid \\u", "JSON.parse : \\u invalide"))?;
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

    /// JSON number → `Int` if integral, else `Float`.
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
            return Err(crate::terr!("JSON.parse: expected value", "JSON.parse : valeur attendue"));
        }
        t.parse::<i64>()
            .map(RtValue::Int)
            .or_else(|_| t.parse::<f64>().map(RtValue::Float))
            .map_err(|_| crate::terr!("JSON.parse: invalid number `{t}`", "JSON.parse : nombre `{t}` invalide"))
    }
}
