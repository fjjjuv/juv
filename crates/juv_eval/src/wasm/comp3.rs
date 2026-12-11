//! Component Model — section 6 `alias` : `sort 0x00 ii name`
//! (export d'instance composant, résolu via `inst_sort`),
//! `sort 0x01 ii name` (export d'instance core → `core_funcs`/
//! `core_globs`), `sort 0x02` (outer — noted, outside v0).

use super::comp::*;
use super::comp0::*;
use super::rd::R;

pub fn aliases(c: &mut Comp, s: &mut R) -> Result<(), String> {
    for _ in 0..s.u32()? {
        let (so, cs) = sort(s)?;
        match s.u8()? {
            0x00 => {
                let (ii, n) = (s.u32()?, str_of(s)?);
                let Some(v) = c.inst_sort(ii, &n, so, cs) else {
                    c.note(&juv_rt::terr!("alias {so}/{cs} \"{n}\" unresolved", "alias {so}/{cs} «{n}» non résolu"));
                    continue;
                };
                push_exval(c, v)?;
            }
            0x01 => {
                let (ii, n) = (s.u32()?, str_of(s)?);
                match c.inst_sort(ii, &n, 0x00, cs) {
                    Some(ExVal::Core(f)) => c.core_funcs.push(f),
                    Some(ExVal::Glob(p, g)) => c.core_globs.push((p, g)),
                    _ => c.note(&juv_rt::terr!(
                        "alias core {cs} \"{n}\" unresolved", "alias core {cs} «{n}» non résolu")),
                }
            }
            0x02 => {
                let _ct = s.u32()?;
                let _ix = s.u32()?;
                c.note(&juv_rt::terr!("alias outer out of v0", "alias outer hors v0"));
            }
            k => return Err(format!("alias kind {k:#x}")),
        }
    }
    Ok(())
}

/// A resolved value → the corresponding sort's index space.
fn push_exval(c: &mut Comp, v: ExVal) -> Result<(), String> {
    match v {
        ExVal::Core(f) => c.core_funcs.push(f),
        ExVal::Glob(p, g) => c.core_globs.push((p, g)),
        ExVal::Func(ix) => {
            let f = c
                .funcs
                .get(ix as usize)
                .cloned()
                .ok_or(juv_rt::terr!("alias: func out of bounds", "alias : func hors bornes"))?;
            c.funcs.push(f);
        }
        ExVal::Inst(ix) => {
            let ci = c
                .cinsts
                .get(ix as usize)
                .cloned()
                .ok_or(juv_rt::terr!("alias: instance out of bounds", "alias : instance hors bornes"))?;
            c.cinsts.push(ci);
        }
    }
    Ok(())
}
