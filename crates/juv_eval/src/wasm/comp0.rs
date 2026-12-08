//! Helpers de lecture binaire composant (scindés de `comp.rs`,
//! règle 150) — `str_of`/`extername`/`semver`/`sort`/`sortidx`
//! partagés par `comp2`/`comp3`/`comp4`.

use super::rd::R;

pub(super) fn str_of(r: &mut R) -> Result<String, String> {
    let n = r.u32()? as usize;
    r.need(n)?;
    let s = String::from_utf8_lossy(&r.b[r.i..r.i + n]).into_owned();
    r.i += n;
    Ok(s)
}

/// `nameattributes` : 0x00/0x01 `len+name`, 0x02 `len+name+attrs`
/// (attributs lus et ignorés — nom conservé).
pub(super) fn extername(r: &mut R) -> Result<String, String> {
    let tag = r.u8()?;
    if tag > 2 {
        return Err("composant : nameattributes inconnu".into());
    }
    let s = str_of(r)?;
    if tag == 2 {
        for _ in 0..r.u32()? {
            match r.u8()? {
                0x00 => {
                    let n = r.u32()? as usize;
                    r.need(n)?;
                    r.i += n;
                }
                0x01 => {
                    semver(r)?;
                }
                _ => {
                    str_of(r)?;
                }
            }
        }
    }
    Ok(s)
}

/// `semversuffix` : `0x00` = 3 u32, sinon nom (pré/build).
pub(super) fn semver(r: &mut R) -> Result<(), String> {
    match r.u8()? {
        0x00 => {
            r.u32()?;
            r.u32()?;
            r.u32()?;
        }
        _ => {
            str_of(r)?;
        }
    }
    Ok(())
}

/// `sort` composant → (octet_sort, octet_csort_optionnel).
pub(super) fn sort(r: &mut R) -> Result<(u8, u8), String> {
    let s = r.u8()?;
    if s == 0x00 {
        let cs = r.u8()?;
        if cs > 0x12 {
            return Err("composant : core sort inconnu".into());
        }
        Ok((0, cs))
    } else if s <= 0x05 {
        Ok((s, 0xff))
    } else {
        Err("composant : sort inconnu".into())
    }
}

/// `sortidx` → (sort, csort(0xff=n/a), idx).
pub(super) fn sortidx(r: &mut R) -> Result<(u8, u8, u32), String> {
    let (s, cs) = sort(r)?;
    Ok((s, cs, r.u32()?))
}
