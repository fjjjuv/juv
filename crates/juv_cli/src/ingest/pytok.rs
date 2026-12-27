//! Lexer Python maison (X1) — tokens + INDENT/DEDENT, lignes
//! logical, `\` continuation, `()`/`[]`/`{}` suppressing Nls.
//! Token/string bodies: `pytoks.rs`/`pytokf.rs`/`pytoke.rs`.

/// Token: raw ident/keyword (`Id`), decoded literals, operator.
#[derive(Debug, Clone, PartialEq)]
pub enum T {
    Nl,
    Ind,
    Ded,
    Eof,
    Id(String),
    Num(f64),
    Str(String),
    /// f-string split: literals + `{expr}` tokens.
    Fs(Vec<FPt>),
    Op(&'static str),
}

/// Morceau de f-string : texte littéral ou tokens de `{expr}`.
#[derive(Debug, Clone, PartialEq)]
pub enum FPt {
    L(String),
    X(Vec<T>),
}

/// `src` → token suite with Ind/Ded/Nl/Eof (indent-aware).
pub fn toks(src: &str) -> Result<Vec<T>, String> {
    let mut lx = Lx {
        b: src.as_bytes(), i: 0, out: Vec::new(),
        inds: vec![0], depth: 0, bol: true, pend_nl: false,
    };
    lx.run()?;
    lx.out.push(T::Nl);
    while lx.inds.len() > 1 {
        lx.inds.pop();
        lx.out.push(T::Ded);
    }
    lx.out.push(T::Eof);
    Ok(lx.out)
}

pub struct Lx<'a> {
    pub b: &'a [u8],
    pub i: usize,
    pub out: Vec<T>,
    pub inds: Vec<usize>,
    pub depth: usize,
    pub bol: bool,
    pub pend_nl: bool,
}

impl Lx<'_> {
    fn run(&mut self) -> Result<(), String> {
        while self.i < self.b.len() {
            if self.bol {
                self.line_start()?;
                continue;
            }
            self.sp();
            if self.i >= self.b.len() {
                break;
            }
            match self.b[self.i] {
                b'\n' => self.nl(),
                b'\r' => self.i += 1,
                b'#' => while self.i < self.b.len() && self.b[self.i] != b'\n' {
                    self.i += 1;
                },
                b'\\' => self.cont(),
                _ => self.tok()?,
            }
        }
        Ok(())
    }

    /// `#` comment or `\` continuation: skips up to the `\n`
    /// included — never an Nl nor an indent effect.
    fn cont(&mut self) {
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
    fn line_start(&mut self) -> Result<(), String> {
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

    fn nl(&mut self) {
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

/// Ligne 1-base du jeton `i` (compte les `Nl` avant).
pub fn line(t: &[T], i: usize) -> usize {
    1 + t[..i.min(t.len())].iter().filter(|x| matches!(x, T::Nl)).count()
}

/// Erreur → préfixée `{ligne}: ` sauf si déjà localisée en amont.
pub fn lerr(t: &[T], i: usize, e: String) -> String {
    let done = e.split_once(':').is_some_and(|(n, _)| {
        !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit())
    });
    if done { e } else { format!("{}: {}", line(t, i), e) }
}
