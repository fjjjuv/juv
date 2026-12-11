//! Lexer of `app {}` manifest literal values (M9.1) —
//! strings, lists, dicts `{ "k" = "v" }`, identifiers/numbers.
//! Aucune exécution de code : littéraux uniquement (sandbox).

/// Literal value admitted in `app { ... }`.
#[derive(Debug)]
pub enum V {
    S(String),
    L(Vec<V>),
    D(Vec<(String, String)>),
}

fn ws(b: &[u8], i: &mut usize) {
    while *i < b.len() && (b[*i] as char).is_whitespace() {
        *i += 1;
    }
}

/// Splits the `app { ... }` block's content into `k = v` items.
pub fn fields(body: &str) -> Result<Vec<(String, V)>, String> {
    let mut out = Vec::new();
    let mut i = 0usize;
    let b = body.as_bytes();
    while i < b.len() {
        ws(b, &mut i);
        if i >= b.len() {
            break;
        }
        if b[i] == b'#' {
            while i < b.len() && b[i] != b'\n' {
                i += 1;
            }
            continue;
        }
        let start = i;
        while i < b.len() && (b[i].is_ascii_alphanumeric() || b[i] == b'_') {
            i += 1;
        }
        if i == start {
            return Err(juv_rt::terr!("manifest: unexpected character '{}'", "manifeste: caractère inattendu '{}'", b[i] as char));
        }
        let key = body[start..i].to_string();
        ws(b, &mut i);
        if i >= b.len() || b[i] != b'=' {
            return Err(juv_rt::terr!("manifest: '=' expected after '{key}'", "manifeste: '=' attendu après '{key}'"));
        }
        i += 1;
        let (v, ni) = value(body, i)?;
        i = ni;
        out.push((key, v));
    }
    Ok(out)
}

fn string(s: &str, mut i: usize) -> Result<(String, usize), String> {
    let b = s.as_bytes();
    let q = b[i];
    i += 1;
    let mut out = String::new();
    while i < b.len() && b[i] != q {
        if b[i] == b'\\' && i + 1 < b.len() {
            i += 1;
        }
        out.push(b[i] as char);
        i += 1;
    }
    if i >= b.len() {
        return Err(juv_rt::terr!("manifest: string unterminated", "manifeste: chaîne non terminée"));
    }
    Ok((out, i + 1))
}

/// Reads a literal value at position `i` → (value, rest).
pub fn value(s: &str, mut i: usize) -> Result<(V, usize), String> {
    let b = s.as_bytes();
    ws(b, &mut i);
    match *b.get(i).ok_or(juv_rt::terr!("manifest: value missing", "manifeste: valeur manquante"))? {
        b'"' | b'\'' => string(s, i).map(|(v, ni)| (V::S(v), ni)),
        b'[' => {
            i += 1;
            let mut items = Vec::new();
            loop {
                ws(b, &mut i);
                match b.get(i) {
                    Some(b']') => return Ok((V::L(items), i + 1)),
                    Some(b',') => i += 1,
                    Some(_) => {
                        let (v, ni) = value(s, i)?;
                        items.push(v);
                        i = ni;
                    }
                    None => return Err(juv_rt::terr!("manifest: ']' missing", "manifeste: ']' manquant")),
                }
            }
        }
        b'{' => {
            i += 1;
            let mut kv = Vec::new();
            loop {
                ws(b, &mut i);
                match b.get(i) {
                    Some(b'}') => return Ok((V::D(kv), i + 1)),
                    Some(b',') => i += 1,
                    Some(b'"') | Some(b'\'') => {
                        let (k, ni) = string(s, i)?;
                        i = ni;
                        ws(b, &mut i);
                        if b.get(i) != Some(&b'=') {
                            return Err(juv_rt::terr!("manifest: '=' expected in dict", "manifeste: '=' attendu dans dict"));
                        }
                        let (V::S(v), ni) = value(s, i + 1)? else {
                            return Err(juv_rt::terr!("manifest: value dict expects string", "manifeste: valeur dict attend chaîne"));
                        };
                        kv.push((k, v));
                        i = ni;
                    }
                    _ => return Err(juv_rt::terr!("manifest: dict expects strings", "manifeste: dict attend des chaînes")),
                }
            }
        }
        c if c.is_ascii_alphanumeric() || c == b'.' || c == b'-' => {
            let start = i;
            while i < b.len()
                && !matches!(b[i], b'[' | b']' | b'{' | b'}' | b'=' | b'\n' | b',')
            {
                i += 1;
            }
            Ok((V::S(s[start..i].trim().to_string()), i))
        }
        c => Err(juv_rt::terr!("manifest: unexpected value '{}'", "manifeste: valeur inattendue '{}'", c as char)),
    }
}
