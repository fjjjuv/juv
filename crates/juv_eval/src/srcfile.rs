//! Reading a *source* file: UTF-8 (with or without BOM) and
//! UTF-16LE/BE (BOM `FF FE` / `FE FF`, the Notepad defaults on
//! Windows). Decoded text keeps a possible leading `\uFEFF`
//! stripped, and the lexer also skips one — in-memory sources
//! stay safe.

use std::io;
use std::path::Path;

/// Reads `p` as source text. UTF-16 (BOM'd) is decoded to UTF-8;
/// a UTF-8 BOM is stripped; invalid UTF-8 stays an error, like
/// `read_to_string` before.
pub fn read_source(p: &Path) -> io::Result<String> {
    let b = std::fs::read(p)?;
    let be = b.starts_with(&[0xFE, 0xFF]);
    if be || b.starts_with(&[0xFF, 0xFE]) {
        let mut u = Vec::with_capacity(b.len() / 2);
        for w in b[2..].chunks_exact(2) {
            let v = u16::from_ne_bytes([w[0], w[1]]);
            u.push(if be { v.swap_bytes() } else { v });
        }
        let s = String::from_utf16_lossy(&u);
        return Ok(s.strip_prefix('\u{feff}').map(str::to_owned).unwrap_or(s));
    }
    String::from_utf8(b)
        .map(|s| s.strip_prefix('\u{feff}').map(str::to_owned).unwrap_or(s))
        .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))
}

#[cfg(test)]
mod tests {
    use super::read_source;
    use std::io::Write;

    fn tmp(name: &str, bytes: &[u8]) -> std::path::PathBuf {
        let p = std::env::temp_dir().join(format!("juv_src_{name}.txt"));
        let mut f = std::fs::File::create(&p).unwrap();
        f.write_all(bytes).unwrap();
        p
    }

    #[test]
    fn utf8_bom_stripped() {
        let p = tmp("bom8", b"\xef\xbb\xbfprint(1)\n");
        assert_eq!(read_source(&p).unwrap(), "print(1)\n");
    }

    #[test]
    fn utf16le_bom_decoded() {
        // "ab\n" UTF-16LE + BOM FF FE
        let b = [0xFF, 0xFE, 0x61, 0x00, 0x62, 0x00, 0x0A, 0x00];
        let p = tmp("bom16le", &b);
        assert_eq!(read_source(&p).unwrap(), "ab\n");
    }

    #[test]
    fn utf16be_bom_decoded() {
        let b = [0xFE, 0xFF, 0x00, 0x61, 0x00, 0x62, 0x00, 0x0A];
        let p = tmp("bom16be", &b);
        assert_eq!(read_source(&p).unwrap(), "ab\n");
    }

    #[test]
    fn plain_utf8_untouched() {
        let p = tmp("plain", "print(\"héllo\")\n".as_bytes());
        assert_eq!(read_source(&p).unwrap(), "print(\"héllo\")\n");
    }

    #[test]
    fn mid_string_bom_kept() {
        // A \uFEFF inside a string literal is data, not a BOM.
        let p = tmp("mid", "x = \"a\u{feff}b\"\n".as_bytes());
        assert_eq!(read_source(&p).unwrap(), "x = \"a\u{feff}b\"\n");
    }
}
