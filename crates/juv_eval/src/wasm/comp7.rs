//! Component Model — section 10 `import` : si le nom est
//! `provided` (with du `instantiate` composant), l'entrée est
//! enregistrée dans l'espace du sort ; sinon **poids mort** — la
//! numérotation des index spaces reste fidèle à la spec.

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

/// Enregistre une valeur `with` dans l'espace du sort attendu.
fn import_prov(c: &mut Comp, n: &str, et: u8, p: Prov)
    -> Result<(), String>
{
    match (et, p) {
        (0x01, Prov::Func(f)) => c.funcs.push(f),
        (0x05, Prov::Inst(ci)) => c.cinsts.push(ci),
        (0x04, Prov::Comp(b)) => c.comps.push(b),
        (0x03, Prov::Type(t)) => c.tys.push(t),
        _ => {
            return Err(format!(
                "import «{n}» : fourniture incompatible (sort {et})"))
        }
    }
    Ok(())
}

/// Import non fourni : poids mort gardant la numérotation.
fn import_dead(c: &mut Comp, n: &str, et: u8) -> Result<(), String> {
    match et {
        0x00 => c.mods.push(None),
        0x01 => c.funcs.push(CFunc::Host(n.to_string())),
        0x03 => c.tys.push(CTy::Other),
        0x04 => c.comps.push(Vec::new()),
        0x05 => c.cinsts.push(CInst::Inline(Default::default())),
        _ => {}
    }
    c.note(&format!("import «{n}» sort {et} non fourni"));
    Ok(())
}
