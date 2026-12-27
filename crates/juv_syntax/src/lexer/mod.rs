//! Juv lexer: text → tokens, with significant indentation
//! handling (INDENT/DEDENT, Python-style).

mod cursor;
mod line;
mod num;
mod scan;
mod words;

pub use cursor::Cursor;
pub use scan::lex;
