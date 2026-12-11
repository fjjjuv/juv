//! Classes `[…]` et quantificateurs `{n,m}` du moteur regex.

use super::jre::Atom;


pub fn cls_a(rs: &[ (char, char) ], neg: bool) -> Atom {
    Atom::Cls { neg, rs: rs.to_vec() }
}

/// `[abc]`, `[^…]`, `[a-z]`, `[\]…]`.
pub fn cls(b: &[char], mut i: usize) -> Result<(Atom, usize), String> {
    i += 1;
    let neg = b.get(i) == Some(&'^');
    if neg {
        i += 1;
    }
    let mut rs = vec![];
    while let Some(&c) = b.get(i) {
        match c {
            ']' => return Ok((Atom::Cls { neg, rs }, i + 1)),
            '\\' => {
                let (a, ni) = super::jrep::esc(b, i)?;
                i = ni;
                match a {
                    Atom::Cls { rs: r2, neg: n2 } => {
                        if n2 { // \D in a class → negative union: we widen
                            rs.push(('\0', '\u{10ffff}'));
                        } else {
                            rs.extend(r2);
                        }
                    }
                    Atom::Ch(ch) => rs.push((ch, ch)),
                    _ => {}
                }
            }
            '-' if rs.last().is_some() && b.get(i + 1) != Some(&']') => {
                i += 1;
                let Some(&hi) = b.get(i)
                    else { return Err("regex : classe malformée".into()) };
                rs.last_mut().unwrap().1 = hi;
                i += 1;
            }
            c => {
                rs.push((c, c));
                i += 1;
            }
        }
    }
    Err(crate::terr!("regex: unclosed '[' class", "regex : classe '[' non fermée"))
}

/// `* + ? {n} {n,} {n,m}` + `?` paresseux.
pub fn quant(b: &[char], i: usize) -> Result<(usize, usize, bool, usize), String> {
    let Some(&c) = b.get(i) else { return Ok((1, 1, false, i)) };
    let (mut lo, mut hi, mut i) = (1usize, usize::MAX, i);
    match c {
        '*' => { lo = 0; i += 1; }
        '+' => i += 1,
        '?' => { lo = 0; hi = 1; i += 1; }
        '{' => {
            let j = b[i..].iter().position(|&c| c == '}')
                .ok_or(crate::terr!("regex: unclosed '{{'", "regex : '{{' non fermée"))?;
            let inner: String = b[i + 1..i + j].iter().collect();
            let ps: Vec<&str> = inner.split(',').collect();
            lo = ps[0].parse().map_err(|_| crate::terr!("regex: invalid {{n}}", "regex : {{n}} invalide"))?;
            hi = match ps.as_slice() {
                [_] => lo,
                [_, e] if e.is_empty() => usize::MAX,
                [_, e] => e.parse().map_err(|_| crate::terr!("regex: invalid {{,m}}", "regex : {{,m}} invalide"))?,
                _ => return Err(crate::terr!("regex: invalid {{…}}", "regex : {{…}} invalide")),
            };
            i += j + 1;
        }
        _ => return Ok((1, 1, false, i)),
    }
    let lazy = b.get(i) == Some(&'?');
    if lazy {
        i += 1;
    }
    Ok((lo, hi, lazy, i))
}
