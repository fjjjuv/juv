//! Character-by-character reading cursor over the source.

/// Simple UTF-8 cursor: position in characters + line/column.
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

    /// Looks at the next character without consuming it.
    pub fn peek(&mut self) -> Option<char> {
        if self.peeked.is_none() {
            self.peeked = Some(self.chars.next());
        }
        self.peeked.unwrap()
    }

    /// Looks at the 2nd character without consuming (clone of the
    /// remaining chars).
    pub fn peek_second(&mut self) -> Option<char> {
        self.peek();
        self.chars.clone().next()
    }

    /// Consumes and returns the next character.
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

    /// Consumes the expected character, else None.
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
