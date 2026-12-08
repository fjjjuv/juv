//! Component Model v0 — marche des sections (suite de `comp.rs`) :
//! modules core → `bin::parse`, instances feuille → `run2::inst_mod`
//! (avec `with` = hors v0), alias d'exports core → espace `core
//! func`, exports `(core func)` résolus → `call_st`. `ccall` =
//! `wasm::call` pour un binaire `0x0d 0x00 0x01 0x00`.
//! Canon/instance composant/with → `Err` explicite (zéro faux).

use super::comp::*;
use super::rd::R;
use crate::error::EvalError;
use crate::json_parse::Json;
use crate::value::Value;
use std::collections::BTreeMap;
use std::sync::Mutex;

static CCOMP: std::sync::OnceLock<Mutex<BTreeMap<String, Comp>>> =
    std::sync::OnceLock::new();

/// `ccall(path, f, args)` — composant → résolution export → core.
pub fn ccall(path: &str, f: &str, a: &[Value], wstr: bool)
    -> Result<Json, EvalError>
{
    let m = CCOMP.get_or_init(|| Mutex::new(BTreeMap::new()));
    let mut map = m.lock().unwrap();
    if !map.contains_key(path) {
        map.insert(path.to_string(), parse(path)?);
    }
    let c = map.get_mut(path).unwrap();
    let Some(&(ii, ref cn)) = c.exports.get(f) else {
        let ns = c.exports.keys().cloned().collect::<Vec<_>>().join(", ");
        return Err(EvalError::new(
            format!("composant : export « {f} » absent (vus : {ns})"), 0));
    };
    super::call::call_st(&mut c.insts[ii], cn, a, wstr)
}

/// `path` (binaire composant) → `Comp` : sections + instances
/// feuilles montées + espace `core func` rempli.
pub fn parse(path: &str) -> Result<Comp, EvalError> {
    let b = std::fs::read(path)
        .map_err(|_| EvalError::new(format!("wasm : « {path} » illisible"), 0))?;
    parse_bytes(&b).map_err(|e| EvalError::new(e, 0))
}

pub fn parse_bytes(b: &[u8]) -> Result<Comp, String> {
    if b.len() < 8 || b[..4] != [0x00, 0x61, 0x73, 0x6d] {
        return Err("composant : magic absent".into());
    }
    if b[4..8] != [0x0d, 0x00, 0x01, 0x00] {
        return Err("composant : layer ≠ composant".into());
    }
    let mut c = Comp::new();
    let mut r = R::new(&b[8..]);
    while !r.done() {
        let id = r.u8()?;
        let sz = r.u32()? as usize;
        r.need(sz)?;
        let mut s = R::new(&r.b[r.i..r.i + sz]);
        r.i += sz;
        section(&mut c, id, &mut s)
            .map_err(|e| format!("section {id} : {e}"))?;
    }
    Ok(c)
}

fn section(c: &mut Comp, id: u8, s: &mut R) -> Result<(), String> {
    match id {
        0 => {} // custom — ignoré
        1 => c.mods.push(Some(super::bin::parse(s.b)?)),
        2 => core_insts(c, s)?,
        4 => c.note("composant imbriqué (section 4) ignoré"),
        5 => comp_insts(c, s)?,
        6 => super::comp3::aliases(c, s)?,
        7 => c.note("types composant (sec 7) hors v0"),
        8 => c.note("canon (sec 8) : ABI canonique hors v0"),
        9 => c.note("start composant (sec 9) ignoré"),
        10 => super::comp3::imports(c, s)?,
        11 => super::comp3::exports(c, s)?,
        12 => c.note("value (sec 12) hors v0"),
        _ => c.note(&format!("section inconnue {id}")),
    }
    Ok(())
}

fn core_insts(c: &mut Comp, s: &mut R) -> Result<(), String> {
    for _ in 0..s.u32()? {
        match s.u8()? {
            0x00 => {
                let mi = s.u32()? as usize;
                let nargs = s.u32()?;
                for _ in 0..nargs {
                    let _n = str_of(s)?;
                    if s.u8()? != 0x12 {
                        return Err("instantiatearg ≠ 0x12".into());
                    }
                    let _i = s.u32()?;
                }
                if nargs > 0 {
                    return Err(
                        "instantiation `with` hors v0 (imports)".into());
                }
                let Some(m) = c.mods.get_mut(mi).and_then(Option::take) else {
                    return Err(format!("moduleidx {mi} hors bornes"));
                };
                let label = format!("comp#{}", c.insts.len());
                let st = super::run2::inst_mod(m, &label)
                    .map_err(|e| e.msg)?;
                c.cinsts.push(CInst::Real(c.insts.len()));
                c.insts.push(st);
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

fn comp_insts(c: &mut Comp, s: &mut R) -> Result<(), String> {
    for _ in 0..s.u32()? {
        match s.u8()? {
            0x00 => {
                let _ci = s.u32()?;
                for _ in 0..s.u32()? {
                    let _n = str_of(s)?;
                    let _ = sortidx(s)?;
                }
                c.note("instantiation de composant hors v0");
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
