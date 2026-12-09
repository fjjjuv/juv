//! Lexer des valeurs littérales du manifeste `app {}` (M9.1) —
//! chaînes, listes, dicts `{ "k" = "v" }`, identifiants/nombres.
//! Aucune exécution de code : littéraux uniquement (sandbox).

/// Valeur littérale admise dans `app { ... }`.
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

/// Découpe le contenu du bloc `app { ... }` en items `k = v`.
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
            return Err(format!("manifeste: caractère inattendu '{}'", b[i] as char));
        }
        let key = body[start..i].to_string();
        ws(b, &mut i);
        if i >= b.len() || b[i] != b'=' {
            return Err(format!("manifeste: '=' attendu après '{key}'"));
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
        return Err("manifeste: chaîne non terminée".into());
    }
    Ok((out, i + 1))
}

/// Lit une valeur littérale à la position `i` → (valeur, suite).
pub fn value(s: &str, mut i: usize) -> Result<(V, usize), String> {
    let b = s.as_bytes();
    ws(b, &mut i);
    match *b.get(i).ok_or("manifeste: valeur manquante")? {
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
                    None => return Err("manifeste: ']' manquant".into()),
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
                            return Err("manifeste: '=' attendu dans dict".into());
                        }
                        let (V::S(v), ni) = value(s, i + 1)? else {
                            return Err("manifeste: valeur dict attend chaîne".into());
                        };
                        kv.push((k, v));
                        i = ni;
                    }
                    _ => return Err("manifeste: dict attend des chaînes".into()),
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
        c => Err(format!("manifeste: valeur inattendue '{}'", c as char)),
    }
}
