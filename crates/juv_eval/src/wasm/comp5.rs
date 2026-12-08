//! Component Model — section 7 `type` : `functype 0x40` (params
//! labellés + résultat unique) → `CTy::Func` pour `canon lift` ;
//! `defvaltype` (record/list/variant/…) consommés → `CTy::Other`
//! (numérotation fidèle) ; componenttype/instancetype → `Err`
//! honnête (non skippable sans parse complet).

use super::comp::*;
use super::comp0::*;
use super::rd::R;

pub fn types(c: &mut Comp, s: &mut R) -> Result<(), String> {
    for _ in 0..s.u32()? {
        c.tys.push(deftype(s)?);
    }
    Ok(())
}

/// `deftype` — functype utile ; le reste est consommé (`Other`)
/// pour garder la numérotation des `typeidx` fidèle.
fn deftype(s: &mut R) -> Result<CTy, String> {
    match s.u8()? {
        0x40 => functype(s),
        0x3f => {
            // resourcetype : rep corevaltype + dtor optionnel.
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
            Err("type component/instance : sec 7 limitée aux functypes"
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
                return Err("resultlist : byte attendu".into());
            }
            None
        }
        b => return Err(format!("resultlist {b:#x}")),
    };
    Ok(CTy::Func { ps, rs })
}
