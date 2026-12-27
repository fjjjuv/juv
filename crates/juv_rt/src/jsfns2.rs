//! `jrep1` — split from `jsfns.rs` (rule 150).

use crate::RtValue;

/// `jrep1(s, from, to)` — JS `str.replace`: **1st** occurrence
/// only (Juv `replace` replaces all = `replaceAll`).
pub(crate) fn jrep1(args: &[RtValue]) -> Result<RtValue, String> {
    match args {
        [RtValue::Str(s), RtValue::Str(from), RtValue::Str(to)] => {
            Ok(RtValue::Str(s.replacen(from.as_str(), to, 1)))
        }
        _ => Err(crate::terr!("replace expects (str, from, to)", "replace attend (str, de, vers)")),
    }
}
