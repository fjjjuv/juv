//! Component Model — section 7 `type` : `functype 0x40` (params
//! labelled + single result) → `CTy::Func` for `canon lift`;
//! `defvaltype` (record/list/variant/…) consommés → `CTy::Other`
//! (faithful numbering); componenttype/instancetype → honest
//! `Err` (not skippable without a full parse).

use super::comp::*;
use super::comp0::*;
use super::rd::R;

pub fn types(c: &mut Comp, s: &mut R) -> Result<(), String> {
    for _ in 0..s.u32()? {
        c.tys.push(deftype(s)?);
    }
    Ok(())
}

/// `deftype` — useful functype; the rest is consumed (`Other`)
/// to keep `typeidx` numbering faithful.
fn deftype(s: &mut R) -> Result<CTy, String> {
    match s.u8()? {
        0x40 => functype(s),
        0x3f => {
            // resourcetype: rep corevaltype + optional dtor.
            s.u8()?;
            if s.u8()? == 0x01 {
                s.u32()?;
            }
            Ok(CTy::Other)
        }
        b if (0x63..=0x7f).contains(&b) => {
            super::comp12::defvaltype(s, b)?;
            Ok(CTy::Other)
        }
        0x41 | 0x42 => {
            Err(juv_rt::terr!("type component/instance: sec 7 limited to functypes", "type component/instance : sec 7 limitée aux functypes")
                .into())
        }
        b => Err(format!("composant : deftype {b:#x}")),
    }
}

/// `functype 0x40` = `vec(labelvaltype)` + `resultlist`
/// (`0x00 valtype` | `0x01 0x00`).
fn functype(s: &mut R) -> Result<CTy, String> {
    let mut ps = Vec::new();
    for _ in 0..s.u32()? {
        str_of(s)?; // label
        ps.push(super::comp12::valtype(s)?);
    }
    let rs = match s.u8()? {
        0x00 => Some(super::comp12::valtype(s)?),
        0x01 => {
            if s.u8()? != 0x00 {
                return Err(juv_rt::terr!("resultlist: byte expected", "resultlist : byte attendu"));
            }
            None
        }
        b => return Err(format!("resultlist {b:#x}")),
    };
    Ok(CTy::Func { ps, rs })
}
