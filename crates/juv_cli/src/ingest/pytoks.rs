//! Token bodies for `pytok.rs`: words/prefixes, numbers,
//! operators, strings (single/triple, r/b/f/u prefixes),
//! f-string split into `FPt::L`/`FPt::X` (sub-lexed).

use super::pytok::{Lx, T};
use super::pytokf::scan_str;

/// Lexes a fragment without indent (`{...}` f-string inside —
/// already bounded by `pytokf::fexpr`). Returns (tokens, bytes read).
pub fn sub_lex(s: &str) -> Result<(Vec<T>, usize), String> {
    let mut lx = Lx {
        b: s.as_bytes(), i: 0, out: Vec::new(),
        inds: vec![0], depth: 0, bol: false, pend_nl: false,
    };
    while lx.i < lx.b.len() {
        lx.sp();
        if lx.i >= lx.b.len() {
            break;
        }
        lx.tok()?;
    }
    Ok((lx.out, lx.i))
}

impl Lx<'_> {
    /// One token: word, number, string or operator.
    pub fn tok(&mut self) -> Result<(), String> {
        let c = self.b[self.i];
        if c == b'_' || c.is_ascii_alphabetic() {
            return self.word();
        }
        if c.is_ascii_digit()
            || (c == b'.'
                && self.b.get(self.i + 1).is_some_and(u8::is_ascii_digit))
        {
            return self.num();
        }
        if c == b'"' || c == b'\'' {
            let (t, n) = scan_str(&self.b[self.i..])?;
            self.i += n;
            self.out.push(t);
        } else {
            self.op()?;
        }
        Ok(())
    }

    /// Ident/keyword, or string prefix (r/f/b/u ≤ 2 chars).
    fn word(&mut self) -> Result<(), String> {
        let t0 = self.i;
        while self.i < self.b.len()
            && (self.b[self.i] == b'_' || self.b[self.i].is_ascii_alphanumeric())
        {
            self.i += 1;
        }
        let w = &self.b[t0..self.i];
        if w.iter().all(|c| matches!(c, b'r' | b'R' | b'f' | b'F' | b'b' | b'B' | b'u' | b'U'))
            && w.len() <= 2
            && matches!(self.b.get(self.i), Some(b'"' | b'\''))
        {
            let (t, n) = scan_str(&self.b[t0..])?;
            self.i = t0 + n;
            self.out.push(t);
        } else {
            self.out.push(T::Id(
                std::str::from_utf8(w).map_err(|_| "utf8")?.into(),
            ));
        }
        Ok(())
    }

    /// int (0x/0o/0b + `_`), float, `1j` refused (json.dumps does it).
    fn num(&mut self) -> Result<(), String> {
        let t0 = self.i;
        let b = self.b;
        if b[self.i] == b'0'
            && matches!(b.get(self.i + 1), Some(b'x' | b'X' | b'o' | b'O' | b'b' | b'B'))
        {
            let base = match b[self.i + 1].to_ascii_lowercase() {
                b'x' => 16,
                b'o' => 8,
                _ => 2,
            };
            self.i += 2;
            while self.i < b.len()
                && (b[self.i].is_ascii_alphanumeric() || b[self.i] == b'_')
            {
                self.i += 1;
            }
            let s: String = std::str::from_utf8(&b[t0 + 2..self.i])
                .map_err(|_| "utf8")?
                .replace('_', "");
            let v = u128::from_str_radix(&s, base)
                .map_err(|_| juv_rt::terr!("invalid integer", "entier invalide"))?;
            self.out.push(T::Num(v as f64));
            return Ok(());
        }
        while self.i < b.len() {
            let c = b[self.i];
            if c.is_ascii_alphanumeric() || matches!(c, b'.' | b'_') {
                self.i += 1;
            } else if matches!(c, b'+' | b'-')
                && matches!(b.get(self.i.wrapping_sub(1)), Some(b'e' | b'E'))
            {
                self.i += 1;
            } else {
                break;
            }
        }
        let raw: String = std::str::from_utf8(&b[t0..self.i])
            .map_err(|_| "utf8")?
            .replace('_', "");
        if raw.ends_with('j') || raw.ends_with('J') {
            return Err(juv_rt::terr!("complex not supported", "complexe non supporté"));
        }
        self.out.push(T::Num(
            raw.parse::<f64>().map_err(|_| juv_rt::terr!("number invalid", "nombre invalide"))?,
        ));
        Ok(())
    }

    /// Longest multi-char operator first, else 1 char.
    fn op(&mut self) -> Result<(), String> {
        const OPS: &[&str] = &[
            "**=", "//=", "<<=", ">>=", ":=", "->", "==", "!=", "<=", ">=",
            "+=", "-=", "*=", "/=", "%=", "@=", "&=", "|=", "^=", "**",
            "//", "<<", ">>", "...", "(", ")", "[", "]", "{", "}", ",",
            ":", ";", ".", "@", "=", "+", "-", "*", "/", "%", "&", "|",
            "^", "~", "<", ">", "!",
        ];
        let s = std::str::from_utf8(&self.b[self.i..]).map_err(|_| "utf8")?;
        let op = OPS.iter().find(|o| s.starts_with(**o));
        match op {
            Some(o) => {
                if matches!(*o, "(" | "[" | "{") {
                    self.depth += 1;
                } else if matches!(*o, ")" | "]" | "}") {
                    self.depth = self.depth.saturating_sub(1);
                }
                self.i += o.len();
                self.out.push(T::Op(o));
                Ok(())
            }
            None => Err(juv_rt::terr!(
                "character unexpected `{}`", "caractère inattendu `{}`",
                self.b[self.i] as char
            )),
        }
    }
}
