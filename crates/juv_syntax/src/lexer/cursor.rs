//! Curseur de lecture caractère par caractère sur le source.

/// Curseur UTF-8 simple : position en caractères + ligne/colonne.
pub struct Cursor<'a> {
    chars: std::str::Chars<'a>,
    peeked: Option<Option<char>>,
    pub line: u32,
    pub col: u32,
}

impl<'a> Cursor<'a> {
    pub fn new(src: &'a str) -> Self {
        Self { chars: src.chars(), peeked: None, line: 1, col: 1 }
    }

    /// Regarde le prochain caractère sans le consommer.
    pub fn peek(&mut self) -> Option<char> {
        if self.peeked.is_none() {
            self.peeked = Some(self.chars.next());
        }
        self.peeked.unwrap()
    }

    /// Regarde le 2ᵉ caractère sans consommer (via clone du chars restant).
    pub fn peek_second(&mut self) -> Option<char> {
        self.peek();
        self.chars.clone().next()
    }

    /// Consomme et retourne le prochain caractère.
    pub fn next(&mut self) -> Option<char> {
        let c = if let Some(p) = self.peeked.take() {
            p
        } else {
            self.chars.next()
        };
        if let Some(ch) = c {
            if ch == '\n' {
                self.line += 1;
                self.col = 1;
            } else {
                self.col += 1;
            }
        }
        c
    }

    /// Consomme le caractère attendu, sinon None.
    pub fn eat(&mut self, expected: char) -> bool {
        if self.peek() == Some(expected) {
            self.next();
            true
        } else {
            false
        }
    }

    pub fn is_eof(&mut self) -> bool {
        self.peek().is_none()
    }
}
