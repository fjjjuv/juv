//! Lexer Python (suite de `pytok.rs`) : `Lx` — continuations,
//! débuts de ligne (INDENT/DEDENT), `\n` et espaces.

use super::pytok::{Lx, T};

impl Lx<'_> {
    /// `#` comment or `\` continuation: skips up to the `\n`
    /// included — never an Nl nor an indent effect.
    pub(super) fn cont(&mut self) {
        while self.i < self.b.len() && self.b[self.i] != b'\n' {
            self.i += 1;
        }
        if self.i < self.b.len() {
            self.i += 1;
        }
        self.bol = false;
    }

    /// Début de ligne : mesure l'indent (lignes vides sautées),
    /// emits Ind/Ded then the previous line's Nl.
    pub(super) fn line_start(&mut self) -> Result<(), String> {
        let mut col = 0usize;
        while self.i < self.b.len() {
            match self.b[self.i] {
                b' ' => col += 1,
                b'\t' => col = col / 8 * 8 + 8,
                _ => break,
            }
            self.i += 1;
        }
        if self.i >= self.b.len()
            || self.b[self.i] == b'\n'
            || self.b[self.i] == b'#'
        {
            while self.i < self.b.len() && self.b[self.i] != b'\n' {
                self.i += 1;
            }
            if self.i < self.b.len() {
                self.i += 1;
            }
            return Ok(());
        }
        if self.depth == 0 {
            if col > *self.inds.last().unwrap_or(&0) {
                self.inds.push(col);
                self.out.push(T::Ind);
            }
            while col < *self.inds.last().unwrap_or(&0) {
                self.inds.pop();
                self.out.push(T::Ded);
            }
            if col != *self.inds.last().unwrap_or(&0) {
                return Err(juv_rt::terr!("inconsistent indentation", "indentation incohérente"));
            }
        }
        self.bol = false;
        if self.pend_nl {
            self.out.push(T::Nl);
            self.pend_nl = false;
        }
        Ok(())
    }

    pub(super) fn nl(&mut self) {
        self.i += 1;
        if self.depth == 0 {
            self.bol = true;
            self.pend_nl = true;
        }
    }

    pub fn sp(&mut self) {
        while self.i < self.b.len() && matches!(self.b[self.i], b' ' | b'\t')
        {
            self.i += 1;
        }
    }
}
