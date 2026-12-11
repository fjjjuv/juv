//! Instantiations (split from comp2, 150 rule) — sec 2 core
//! instances with `with` (args → comp6::with_map → inst_link),
//! sec 5 instances composant (args `with` → provided →
//! parse_prov récursif → CInst::Nested).

use super::comp::*;
use super::comp0::*;
use super::rd::R;
use std::collections::BTreeMap;

/// `(name, 0x12, instidx)` — paires `with` (module-name →
/// provider instance); `fimps/gimps` resolution is in
/// `comp6::with_map` (the module only leaves after).
pub fn with_args(s: &mut R) -> Result<Vec<(String, u32)>, String> {
    let mut a = Vec::new();
    for _ in 0..s.u32()? {
        let n = str_of(s)?;
        if s.u8()? != 0x12 {
            return Err(juv_rt::terr!("instantiatearg != instance", "instantiatearg ≠ instance"));
        }
        a.push((n, s.u32()?));
    }
    Ok(a)
}

pub fn core_insts(c: &mut Comp, s: &mut R) -> Result<(), String> {
    for _ in 0..s.u32()? {
        match s.u8()? {
            0x00 => {
                let mi = s.u32()? as usize;
                let a = with_args(s)?;
                let Some(m) =
                    c.mods.get_mut(mi).and_then(Option::take)
                else {
                    return Err(juv_rt::terr!("moduleidx {mi} out of bounds", "moduleidx {mi} hors bornes"));
                };
                let (ln, gv) = super::comp6::with_map(c, &m, &a)?;
                let label = format!("comp#{}", c.cinsts.len());
                let st = super::run2::inst_link(m, &label, &ln, &gv)
                    .map_err(|e| e.msg)?;
                c.cinsts.push(CInst::Real(super::wlink::push(st)));
            }
            0x01 => {
                let mut ex = BTreeMap::new();
                for _ in 0..s.u32()? {
                    let n = str_of(s)?;
                    let (cs, ix) = (s.u8()?, s.u32()?);
                    ex.insert(n, (0x00, cs, ix)); // sortidx core
                }
                c.cinsts.push(CInst::Inline(ex));
            }
            k => return Err(format!("instanceexpr {k:#x}")),
        }
    }
    Ok(())
}

pub fn comp_insts(c: &mut Comp, s: &mut R) -> Result<(), String> {
    for _ in 0..s.u32()? {
        match s.u8()? {
            0x00 => {
                let ci = s.u32()? as usize;
                let mut prov = BTreeMap::new();
                for _ in 0..s.u32()? {
                    let n = str_of(s)?;
                    let si = sortidx(s)?;
                    prov.insert(n, si);
                }
                let prov = super::comp6::resolve_prov(c, &prov)?;
                let Some(b) = c.comps.get(ci) else {
                    return Err(juv_rt::terr!("componentidx {ci} out of bounds", "componentidx {ci} hors bornes"));
                };
                let nested = super::comp2::parse_prov(b, &prov)?;
                c.cinsts.push(CInst::Nested(std::sync::Arc::new(nested)));
            }
            0x01 => {
                let mut ex = BTreeMap::new();
                for _ in 0..s.u32()? {
                    let n = extername(s)?;
                    let (so, cs, ix) = sortidx(s)?;
                    ex.insert(n, (so, cs, ix));
                }
                c.cinsts.push(CInst::Inline(ex));
            }
            k => return Err(format!("instanceexpr comp {k:#x}")),
        }
    }
    Ok(())
}
