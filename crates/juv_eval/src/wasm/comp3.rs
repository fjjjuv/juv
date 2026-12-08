//! Component Model v0 — sections 6/10/11 (suite de `comp2`,
//! règle 150) : `alias` remplit l'espace `core func` (alias
//! d'export d'instance core `0x01` ; alias d'export d'instance
//! composant `0x00` résolu via `inst_export`), `import`/`export`
//! listés, `export (core func)` relié à la fn core réelle.

use super::comp::*;
use super::rd::R;

/// Sec 6 — `alias` : `sort 0x00 instidx name` (export d'instance
/// composant), `sort 0x01 instidx name` (export d'instance core),
/// `sort 0x02 ct idx` (outer — hors v0, noté).
pub fn aliases(c: &mut Comp, s: &mut R) -> Result<(), String> {
    for _ in 0..s.u32()? {
        let (so, cs) = sort(s)?;
        match s.u8()? {
            0x00 | 0x01 => {
                let ii = s.u32()?;
                let n = str_of(s)?;
                // sort=core+func ET kind=0x01 : alias direct dans
                // l'espace des instances core.
                if so == 0x00 && cs == 0x00 {
                    if let Some(f) = c.inst_export(ii, &n) {
                        c.core_funcs.push(f);
                        continue;
                    }
                }
                c.note(&format!("alias {so}/{cs} «{n}» non résolu"));
            }
            0x02 => {
                let _ct = s.u32()?;
                let _ix = s.u32()?;
                c.note("alias outer hors v0");
            }
            k => return Err(format!("alias kind {k:#x}")),
        }
    }
    Ok(())
}

/// Sec 10 — `import` : nom + `externtype` listés dans `notes`
/// (les imports peupleraient les index spaces — hors v0, un
/// export référençant un import ne résoudra pas → erreur nette).
pub fn imports(c: &mut Comp, s: &mut R) -> Result<(), String> {
    for _ in 0..s.u32()? {
        let n = extername(s)?;
        let et = externtype(s)?;
        c.note(&format!("import «{n}» : {et}"));
    }
    Ok(())
}

/// Sec 11 — `export` : `nameattributes + sortidx + externtype?`
/// (l'optionnel est tenté **en dernier** ou suivi d'une entrée
/// parseable — sinon le curseur recule). Seuls `(core func)`
/// sont reliés ; sorts canon → note explicite.
pub fn exports(c: &mut Comp, s: &mut R) -> Result<(), String> {
    let cnt = s.u32()?;
    for e in 0..cnt {
        let n = extername(s)?;
        let (so, cs, ix) = sortidx(s)?;
        maybe_externtype(s, e + 1 == cnt)?;
        match (so, cs) {
            (0x00, 0x00) => {
                let Some(f) = c.resolve_core(cs, ix) else {
                    return Err(format!(
                        "export «{n}» : func core idx {ix} absent"));
                };
                c.exports.insert(n, f);
            }
            (0x01, _) => c.note(&format!(
                "export «{n}» canon (ABI) hors v0")),
            _ => c.note(&format!(
                "export «{n}» sort {so}/{cs} hors v0")),
        }
    }
    Ok(())
}

/// `externtype?` optionnel : tentative bornée — accepté si le
/// curseur finit la section OU si l'entrée suivante s'ouvre sur
/// un `nameattributes` valide ; sinon retour arrière.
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

/// Position courante = début plausible d'une entrée export :
/// `nameattributes` (tag ≤2) + `len` dans les bornes.
fn next_is_nameattr(s: &R) -> bool {
    let b = s.b;
    if s.i + 1 >= b.len() || b[s.i] > 2 {
        return false;
    }
    // LEB du len (1-2 octets plausibles) + bornes du nom.
    let (len, off) = match (b[s.i + 1], s.i + 2 < b.len()) {
        (v, _) if v < 0x80 => (v as usize, s.i + 2),
        (v, true) if v >= 0x80 => {
            ((v & 0x7f) as usize | ((b[s.i + 2] as usize) << 7), s.i + 3)
        }
        _ => return false,
    };
    off + len <= b.len()
}

/// `externtype` — consommé (desc conservée comme texte bref).
pub(super) fn externtype(r: &mut R) -> Result<String, String> {
    Ok(match r.u8()? {
        0x00 => {
            let cs = r.u8()?;
            format!("core {cs} t{}", r.u32()?)
        }
        t @ (0x01 | 0x04 | 0x05) => format!("t{t} {}", r.u32()?),
        0x02 => match r.u8()? {
            0x00 => format!("value eq {}", r.u32()?),
            _ => format!("value t{}", r.u8()?),
        },
        0x03 => match r.u8()? {
            0x00 => format!("type eq {}", r.u32()?),
            _ => "type sub".into(),
        },
        t => return Err(format!("composant : externtype {t:#x}")),
    })
}
