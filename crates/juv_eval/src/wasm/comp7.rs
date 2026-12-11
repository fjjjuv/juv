//! Component Model — section 10 `import`: if the name is
//! `provided` (component `instantiate`'s with), the entry is
//! registered in the sort's space; else **dead weight** —
//! index-space numbering stays faithful to the spec.

use super::comp::*;
use super::comp0::*;
use super::rd::R;

pub fn imports(c: &mut Comp, s: &mut R) -> Result<(), String> {
    for _ in 0..s.u32()? {
        let n = extername(s)?;
        let (et, _ix) = super::comp8::externtype(s)?;
        match c.provided.get(&n).cloned() {
            Some(p) => import_prov(c, &n, et, p)?,
            None => import_dead(c, &n, et)?,
        }
    }
    Ok(())
}

/// Registers a `with` value in the expected sort's space.
fn import_prov(c: &mut Comp, n: &str, et: u8, p: Prov)
    -> Result<(), String>
{
    match (et, p) {
        (0x01, Prov::Func(f)) => c.funcs.push(f),
        (0x05, Prov::Inst(ci)) => c.cinsts.push(ci),
        (0x04, Prov::Comp(b)) => c.comps.push(b),
        (0x03, Prov::Type(t)) => c.tys.push(t),
        _ => {
            return Err(juv_rt::terr!(
                "import \"{n}\": incompatible supply (sort {et})",
                "import «{n}» : fourniture incompatible (sort {et})"
            ));
        }
    }
    Ok(())
}

/// Unprovided import: dead weight keeping the numbering.
fn import_dead(c: &mut Comp, n: &str, et: u8) -> Result<(), String> {
    match et {
        0x00 => c.mods.push(None),
        0x01 => c.funcs.push(CFunc::Host(n.to_string())),
        0x03 => c.tys.push(CTy::Other),
        0x04 => c.comps.push(Vec::new()),
        0x05 => c.cinsts.push(CInst::Inline(Default::default())),
        _ => {}
    }
    c.note(&juv_rt::terr!("import \"{n}\" sort {et} not provided", "import «{n}» sort {et} non fourni"));
    Ok(())
}
