//! Component Model — section 11 `export` + lecture `externtype` :
//! `nameattributes + sortidx + externtype?` ; `resolve` couvre
//! core func/global, func, instance → `exports` (ExVal).

use super::comp::*;
use super::comp0::*;
use super::rd::R;

pub fn exports(c: &mut Comp, s: &mut R) -> Result<(), String> {
    let cnt = s.u32()?;
    for e in 0..cnt {
        let n = extername(s)?;
        let (so, cs, ix) = sortidx(s)?;
        maybe_externtype(s, e + 1 == cnt)?;
        match c.resolve(so, cs, ix) {
            Some(v) => {
                c.exports.insert(n, v);
            }
            None => c.note(&juv_rt::terr!(
                "export \"{n}\" sort {so}/{cs} unresolved", "export «{n}» sort {so}/{cs} non résolu")),
        }
    }
    Ok(())
}

/// optional `externtype?`: bounded attempt — accepted if the
/// cursor ends the section OR the next entry opens on a
/// valid `nameattributes`; else backtrack.
fn maybe_externtype(s: &mut R, last: bool) -> Result<(), String> {
    if s.done() {
        return Ok(());
    }
    let save = s.i;
    if externtype(s).is_ok()
        && (last && s.done() || !last && next_is_nameattr(s))
    {
        return Ok(());
    }
    s.i = save;
    Ok(())
}

/// Current position = plausible start of an export entry:
/// `nameattributes` (tag ≤2) + `len` within bounds.
fn next_is_nameattr(s: &R) -> bool {
    let b = s.b;
    if s.i + 1 >= b.len() || b[s.i] > 2 {
        return false;
    }
    let (len, off) = match (b[s.i + 1], s.i + 2 < b.len()) {
        (v, _) if v < 0x80 => (v as usize, s.i + 2),
        (v, true) if v >= 0x80 => {
            ((v & 0x7f) as usize | ((b[s.i + 2] as usize) << 7), s.i + 3)
        }
        _ => return false,
    };
    off + len <= b.len()
}

/// `externtype` → (tag_sort, index/secondaire) — consommé.
/// 0x00 = core module (`0x11 idx`), 0x01 func, 0x02 value,
/// 0x03 type, 0x04 component, 0x05 instance.
pub(super) fn externtype(r: &mut R) -> Result<(u8, u32), String> {
    Ok(match r.u8()? {
        0x00 => {
            if r.u8()? != 0x11 {
                return Err(juv_rt::terr!("externtype core != module", "externtype core ≠ module"));
            }
            (0x00, r.u32()?)
        }
        t @ (0x01 | 0x04 | 0x05) => (t, r.u32()?),
        0x02 => match r.u8()? {
            0x00 => (0x02, r.u32()?),
            v => (0x02, v as u32),
        },
        0x03 => match r.u8()? {
            0x00 => (0x03, r.u32()?),
            _ => (0x03, u32::MAX),
        },
        t => return Err(format!("composant : externtype {t:#x}")),
    })
}
