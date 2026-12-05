//! Lexer Juv : texte → tokens, avec gestion de l'indentation
//! significative (INDENT/DEDENT à la Python).

mod cursor;
mod line;
mod scan;
mod words;

pub use cursor::Cursor;
pub use scan::lex;
