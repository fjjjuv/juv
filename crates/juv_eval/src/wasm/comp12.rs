//! defvaltype (record/variant/list/…) — consommés entièrement,
//! resultat CTy::Other ; la numerotation typeidx reste exacte.

use super::comp::CT;
use super::rd::R;

use super::comp0::str_of;

/// `defvaltype` est dans `comp12` (règle 150).
pub fn valtype(s: &mut R) -> Result<CT, String> {
    if s.i >= s.b.len() {
        return Err("valtype : fin de section".into());
    }
    let b = s.b[s.i];
    if b < 0x63 || b >= 0x80 {
        return Ok(CT::Ty(s.u32()?)); // typeidx (LEB, 0x80+ = suite)
    }
    s.i += 1;
    Ok(match b {
        0x7f => CT::Bool,
        0x7e => CT::S(8),
        0x7d => CT::U(8),
        0x7c => CT::S(16),
        0x7b => CT::U(16),
        0x7a => CT::S(32),
        0x79 => CT::U(32),
        0x78 => CT::S(64),
        0x77 => CT::U(64),
        0x76 => CT::F(32),
        0x75 => CT::F(64),
        0x74 => CT::Char,
        0x73 => CT::Str,
        b => return Err(format!("primvaltype {b:#x}")),
    })
}

/// `defvaltype` — consommé entièrement, résultat `Other`
/// (les types composés ne servent pas au lift v0… mais la
/// numérotation `typeidx` doit rester exacte).
pub fn defvaltype(s: &mut R, b: u8) -> Result<(), String> {
    match b {
        0x73..=0x7f => {} // primvaltype seul
        0x72 => {
            // record : vec(labelvaltype)
            for _ in 0..s.u32()? {
                str_of(s)?;
                valtype(s)?;
            }
        }
        0x71 => {
            // variant : vec(labellit + valtype? + 0x00)
            for _ in 0..s.u32()? {
                str_of(s)?;
                if s.u8()? == 0x01 {
                    valtype(s)?;
                }
                if s.u8()? != 0x00 {
                    return Err("variant : case byte attendu".into());
                }
            }
        }
        0x70 | 0x6b => {
            valtype(s)?; // list t / option t
        }
        0x67 => {
            valtype(s)?; // list t len
            s.u32()?;
        }
        0x6f => {
            for _ in 0..s.u32()? {
                valtype(s)?; // tuple
            }
        }
        0x6e | 0x6d => {
            // flags / enum : vec(labellit)
            for _ in 0..s.u32()? {
                str_of(s)?;
            }
        }
        0x6a | 0x66 | 0x65 => {
            // result/stream/future : `<valtype>?` ×(1|2)
            if s.u8()? == 0x01 {
                valtype(s)?;
            }
            if b == 0x6a && s.u8()? == 0x01 {
                valtype(s)?;
            }
        }
        0x69 | 0x68 => {
            s.u32()?; // own/borrow : typeidx
        }
        0x63 => {
            valtype(s)?; // map k v
            valtype(s)?;
        }
        b => return Err(format!("defvaltype {b:#x}")),
    }
    Ok(())
}
