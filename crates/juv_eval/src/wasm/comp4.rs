//! Component Model — section 8 `canon` + section 9 `start` +
//! **ABI canonique** (`call_func` = `canon lift` exécuté) :
//! params → lower_flat (scalaires i32/i64/f32/f64, `string` utf8 =
//! `(ptr,len)` written via `realloc` in `memory`); result =
//! lift_flat (flat>1 → retptr i32 lu en mémoire) ; `post-return`
//! called with the raw results. A `lift`'s `lower` = the original
//! core fn (identity); lowering a host func → `Err`.

use super::comp::*;
use super::rd::R;

/// Sec 8 — `canon` : `0x00 0x00 f opts ft` = lift → `funcs` ;
/// `0x01 0x00 f opts` = lower → `core_funcs`; resource.* → note.
pub fn canons(c: &mut Comp, s: &mut R) -> Result<(), String> {
    for _ in 0..s.u32()? {
        match s.u8()? {
            0x00 => {
                if s.u8()? != 0x00 {
                    return Err("canon lift : sort ≠ func".into());
                }
                let f = s.u32()?;
                let o = opts(c, s)?;
                let ft = s.u32()? as usize;
                let cf = c
                    .resolve_core(0x00, f)
                    .ok_or(juv_rt::terr!("canon lift: missing core func", "canon lift : core func absente"))?;
                let (ps, rs) = match c.tys.get(ft) {
                    Some(CTy::Func { ps, rs }) => (ps.clone(), *rs),
                    _ => {
                        return Err(
                            juv_rt::terr!("canon lift: typeidx is not a functype", "canon lift : typeidx n'est pas un functype")
                                .into(),
                        )
                    }
                };
                c.funcs.push(CFunc::Lift { cf, o, ps, rs });
            }
            0x01 => {
                if s.u8()? != 0x00 {
                    return Err("canon lower : sort ≠ func".into());
                }
                let f = s.u32()? as usize;
                let _o = opts(c, s)?; // parsés (avancée du curseur)
                match c.funcs.get(f) {
                    Some(CFunc::Lift { cf, .. }) => {
                        c.core_funcs.push(cf.clone());
                    }
                    _ => {
                        return Err(
                            juv_rt::terr!("canon lower: host func not lowerable", "canon lower : func hôte non lowerable"))
                    }
                }
            }
            0x02..=0x04 => {
                let _t = s.u32()?;
                c.note(&juv_rt::terr!("canon resource.* (handles) out of v0", "canon resource.* (handles) hors v0"));
            }
            k => return Err(juv_rt::terr!("canon {k:#x} out of v0", "canon {k:#x} hors v0")),
        }
    }
    Ok(())
}

/// `opts` = vec(canonopt) : 0x00/01/02 encodage, 0x03 memory,
/// 0x04 realloc, 0x05 post-return (core funcidx → `CoreFn`).
fn opts(c: &Comp, s: &mut R) -> Result<CanonOpts, String> {
    let mut o = CanonOpts::default();
    for _ in 0..s.u32()? {
        match s.u8()? {
            e @ (0x00 | 0x01 | 0x02) => o.enc = e,
            0x03 => o.mem = Some(s.u32()?),
            0x04 => {
                let f = s.u32()?;
                o.realloc = Some(
                    c.resolve_core(0x00, f)
                        .ok_or(juv_rt::terr!("canonopt realloc: missing func", "canonopt realloc : func absente"))?,
                );
            }
            0x05 => {
                let f = s.u32()?;
                o.post = Some(
                    c.resolve_core(0x00, f)
                        .ok_or(juv_rt::terr!("canonopt post-return: missing func", "canonopt post-return : func absente"))?,
                );
            }
            k => return Err(format!("canonopt {k:#x}")),
        }
    }
    Ok(o)
}

/// Sec 9 — `start f args r`: launched at instantiation (= parse).
/// out-of-v0 `value` index space → non-empty args = honest note.
pub fn start(c: &mut Comp, s: &mut R) -> Result<(), String> {
    let f = s.u32()? as usize;
    let nargs = s.u32()?;
    let mut args = Vec::new();
    for _ in 0..nargs {
        args.push(s.u32()?); // valueidx — espace non suivi
    }
    let _r = s.u32()?;
    if nargs > 0 {
        c.note(&juv_rt::terr!("start with args (values) out of v0", "start avec args (values) hors v0"));
        return Ok(());
    }
    match c.funcs.get(f) {
        Some(CFunc::Lift { .. }) => {
            super::comp9::call_func(c, f as u32, &[])?;
        }
        _ => c.note(&juv_rt::terr!("start: func not lifted", "start : func non liftée")),
    }
    Ok(())
}
