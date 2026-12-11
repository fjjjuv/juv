//! Flottants + conversions (T2) — f32/f64 cmp/arith et `Cv`
//! 0xa7..=0xbf (wrap/extend/trunc/convert/demote/reinterpret).
//! `trunc` traps NaN and out-of-bounds; `nearest` = ties-to-even.

use super::bin::V;

macro_rules! pi {
    ($vs:ident, $T:ident) => {
        match $vs.pop() {
            Some(V::$T(i)) => i,
            _ => {
                return Err(juv_rt::lang::t(
                    concat!("wasm: ", stringify!($T), " expected"),
                    concat!("wasm : ", stringify!($T), " attendu"),
                ).into());
            }
        }
    };
}

macro_rules! fbin {
    ($vs:ident, $T:ident, $f:expr) => {{
        let b = pi!($vs, $T);
        let a = pi!($vs, $T);
        V::$T($f(a, b))
    }};
    ($vs:ident, $T:ident, $f:expr, i32) => {{
        let b = pi!($vs, $T);
        let a = pi!($vs, $T);
        V::I32($f(a, b) as i32)
    }};
}

/// f32 : 0x5b..=0x60 cmp (→i32), 0x8b..=0x98 arith.
pub fn f32op(op: u8, vs: &mut Vec<V>) -> Result<V, String> {
    Ok(match op {
        0x5b => fbin!(vs, F32, |a, b| a == b, i32),
        0x5c => fbin!(vs, F32, |a, b| a != b, i32),
        0x5d => fbin!(vs, F32, |a, b| a < b, i32),
        0x5e => fbin!(vs, F32, |a, b| a > b, i32),
        0x5f => fbin!(vs, F32, |a, b| a <= b, i32),
        0x60 => fbin!(vs, F32, |a, b| a >= b, i32),
        0x8b => V::F32(pi!(vs, F32).abs()),
        0x8c => V::F32(-pi!(vs, F32)),
        0x8d => V::F32(pi!(vs, F32).ceil()),
        0x8e => V::F32(pi!(vs, F32).floor()),
        0x8f => V::F32(pi!(vs, F32).trunc()),
        0x90 => V::F32(pi!(vs, F32).round_ties_even()),
        0x91 => V::F32(pi!(vs, F32).sqrt()),
        0x92 => fbin!(vs, F32, |a, b| a + b),
        0x93 => fbin!(vs, F32, |a, b| a - b),
        0x94 => fbin!(vs, F32, |a, b| a * b),
        0x95 => fbin!(vs, F32, |a, b| a / b),
        0x96 => fbin!(vs, F32, f32::min),
        0x97 => fbin!(vs, F32, f32::max),
        0x98 => fbin!(vs, F32, f32::copysign),
        _ => return Err(format!("wasm : op f32 0x{op:02x}")),
    })
}

/// f64 : 0x61..=0x66 cmp (→i32), 0x99..=0xa6 arith.
pub fn f64op(op: u8, vs: &mut Vec<V>) -> Result<V, String> {
    Ok(match op {
        0x61 => fbin!(vs, F64, |a, b| a == b, i32),
        0x62 => fbin!(vs, F64, |a, b| a != b, i32),
        0x63 => fbin!(vs, F64, |a, b| a < b, i32),
        0x64 => fbin!(vs, F64, |a, b| a > b, i32),
        0x65 => fbin!(vs, F64, |a, b| a <= b, i32),
        0x66 => fbin!(vs, F64, |a, b| a >= b, i32),
        0x99 => V::F64(pi!(vs, F64).abs()),
        0x9a => V::F64(-pi!(vs, F64)),
        0x9b => V::F64(pi!(vs, F64).ceil()),
        0x9c => V::F64(pi!(vs, F64).floor()),
        0x9d => V::F64(pi!(vs, F64).trunc()),
        0x9e => V::F64(pi!(vs, F64).round_ties_even()),
        0x9f => V::F64(pi!(vs, F64).sqrt()),
        0xa0 => fbin!(vs, F64, |a, b| a + b),
        0xa1 => fbin!(vs, F64, |a, b| a - b),
        0xa2 => fbin!(vs, F64, |a, b| a * b),
        0xa3 => fbin!(vs, F64, |a, b| a / b),
        0xa4 => fbin!(vs, F64, f64::min),
        0xa5 => fbin!(vs, F64, f64::max),
        0xa6 => fbin!(vs, F64, f64::copysign),
        _ => return Err(format!("wasm : op f64 0x{op:02x}")),
    })
}

/// `f` → bounded int, NaN/infinite/out-of-bounds = trap.
fn trunc_f(f: f64, lo: f64, hi: f64) -> Result<i64, String> {
    if f.is_nan() || f.is_infinite() || f < lo || f > hi {
        return Err(juv_rt::terr!("wasm: truncation out of bounds", "wasm : troncature hors bornes"));
    }
    Ok(f.trunc() as i64)
}

/// Conversions 0xa7..=0xbf.
pub fn cv(op: u8, vs: &mut Vec<V>) -> Result<(), String> {
    let v = match op {
        0xa7 => V::I32(pi!(vs, I64) as i32),
        0xa8 => V::I32(trunc_f(pi!(vs, F32) as f64, -2147483649.0, 2147483648.0)? as i32),
        0xa9 => V::I32(trunc_f(pi!(vs, F32) as f64, -1.0, 4294967296.0)? as u32 as i32),
        0xaa => V::I32(trunc_f(pi!(vs, F64), -2147483649.0, 2147483648.0)? as i32),
        0xab => V::I32(trunc_f(pi!(vs, F64), -1.0, 4294967296.0)? as u32 as i32),
        0xac => V::I64(pi!(vs, I32) as i64),
        0xad => V::I64(pi!(vs, I32) as u32 as i64),
        0xae => V::I64(trunc_f(pi!(vs, F32) as f64, -9223372036854775809.0, 9223372036854775808.0)?),
        0xaf => V::I64(trunc_f(pi!(vs, F32) as f64, -1.0, 18446744073709551616.0)? as u64 as i64),
        0xb0 => V::I64(trunc_f(pi!(vs, F64), -9223372036854775809.0, 9223372036854775808.0)?),
        0xb1 => V::I64(trunc_f(pi!(vs, F64), -1.0, 18446744073709551616.0)? as u64 as i64),
        0xb2 => V::F32(pi!(vs, I32) as f32),
        0xb3 => V::F32(pi!(vs, I32) as u32 as f32),
        0xb4 => V::F32(pi!(vs, I64) as f32),
        0xb5 => V::F32(pi!(vs, I64) as u64 as f32),
        0xb6 => V::F32(pi!(vs, F64) as f32),
        0xb7 => V::F64(pi!(vs, I32) as f64),
        0xb8 => V::F64(pi!(vs, I32) as u32 as f64),
        0xb9 => V::F64(pi!(vs, I64) as f64),
        0xba => V::F64(pi!(vs, I64) as u64 as f64),
        0xbb => V::F64(pi!(vs, F32) as f64),
        0xbc => V::I32(pi!(vs, F32).to_bits() as i32),
        0xbd => V::I64(pi!(vs, F64).to_bits() as i64),
        0xbe => V::F32(f32::from_bits(pi!(vs, I32) as u32)),
        0xbf => V::F64(f64::from_bits(pi!(vs, I64) as u64)),
        0xc0 => V::I32(pi!(vs, I32) as i8 as i32),
        0xc1 => V::I32(pi!(vs, I32) as i16 as i32),
        0xc2 => V::I64(pi!(vs, I64) as i8 as i64),
        0xc3 => V::I64(pi!(vs, I64) as i16 as i64),
        0xc4 => V::I64(pi!(vs, I64) as i32 as i64),
        _ => return Err(format!("wasm : conversion 0x{op:02x}")),
    };
    vs.push(v);
    Ok(())
}
