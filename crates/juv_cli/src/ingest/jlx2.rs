//! Julia lexer v0 (suite de `jlx.rs`) : corps `"…"`/`'…'`.

/// `"…"` / `'…'` → `T::Str` (Julia char = one-char string).
pub(super) fn str(b: &[u8], i: usize) -> Result<(String, usize), String> {
    let q = b[i];
    let (mut j, mut s) = (i + 1, Vec::new());
    while j < b.len() {
        match b[j] {
            b'\\' => {
                let e = b.get(j + 1).copied().unwrap_or(b'\\');
                s.push(match e {
                    b'n' => b'\n',
                    b't' => b'\t',
                    b'r' => b'\r',
                    b'0' => 0,
                    e => e,
                });
                j += 2;
            }
            c if c == q => return Ok((String::from_utf8_lossy(&s).into(), j + 1)),
            b'\n' if q == b'\'' => return Err(juv_rt::terr!("char unclosed", "char non fermé")),
            c => {
                s.push(c);
                j += 1;
            }
        }
    }
    Err(juv_rt::terr!("string unclosed", "chaîne non fermée"))
}
