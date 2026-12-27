//! Token bodies (suite de `pytoks.rs`) : nombres (int
//! 0x/0o/0b + `_`, float, `1j` refusé) et opérateurs.

use super::pytok::{Lx, T};

impl Lx<'_> {
    /// int (0x/0o/0b + `_`), float, `1j` refused (json.dumps does it).
    pub(super) fn num(&mut self) -> Result<(), String> {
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
    pub(super) fn op(&mut self) -> Result<(), String> {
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
