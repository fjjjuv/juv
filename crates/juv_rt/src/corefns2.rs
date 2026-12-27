//! `range` — split from `corefns.rs` (rule 150).

use crate::RtValue;

/// range(stop) | range(start, stop) | range(start, stop, step)
pub(crate) fn range(args: &[RtValue]) -> Result<RtValue, String> {
    let to_i = |v: &RtValue| match v {
        RtValue::Int(i) => Ok(*i),
        _ => Err(crate::terr!("range expects ints", "range attend des int")),
    };
    let (start, stop, step) = match args {
        [a] => (0, to_i(a)?, 1),
        [a, b] => (to_i(a)?, to_i(b)?, 1),
        [a, b, c] => (to_i(a)?, to_i(b)?, to_i(c)?),
        _ => return Err(crate::terr!("range expects 1-3 args, got {}", "range attend 1-3 args, reçu {}", args.len())),
    };
    if step == 0 {
        return Err(crate::terr!("range: zero step", "range: step nul"));
    }
    let mut out = Vec::new();
    let mut i = start;
    while if step > 0 { i < stop } else { i > stop } {
        out.push(RtValue::Int(i));
        i += step;
    }
    Ok(RtValue::list(out))
}
