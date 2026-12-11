//! Numérique Wasm (T2) — tests/cmp/arith i32 i64 f32 f64 +
//! conversions (`Cv`) → `num2.rs`. Traps: div 0, `MIN/-1`
//! overflow, out-of-bounds trunc — clean errors, no panic.

use super::bin::V;
use super::dec::Op;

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

macro_rules! bin {
    ($vs:ident, $T:ident, $f:expr) => {{
        let b = pi!($vs, $T);
        let a = pi!($vs, $T);
        $f(a, b)
    }};
}

/// Signed/unsigned int comparison → i32 (op - base ∈ 1..=9).
fn cmp(rel: u8, a: i64, b: i64) -> i32 {
    let (au, bu) = (a as u64, b as u64);
    (match rel {
        1 => a == b,
        2 => a != b,
        3 => a < b,
        4 => au < bu,
        5 => a > b,
        6 => au > bu,
        7 => a <= b,
        8 => au <= bu,
        9 => a >= b,
        _ => au >= bu,
    }) as i32
}

fn i32a(op: u8, vs: &mut Vec<V>) -> Result<V, String> {
    Ok(V::I32(match op {
        0x67 => pi!(vs, I32).leading_zeros() as i32,
        0x68 => pi!(vs, I32).trailing_zeros() as i32,
        0x69 => pi!(vs, I32).count_ones() as i32,
        0x6a => bin!(vs, I32, |a: i32, b: i32| a.wrapping_add(b)),
        0x6b => bin!(vs, I32, |a: i32, b: i32| a.wrapping_sub(b)),
        0x6c => bin!(vs, I32, |a: i32, b: i32| a.wrapping_mul(b)),
        0x6d => div32(vs, true)?,
        0x6e => div32(vs, false)?,
        0x6f => rem32(vs, true)?,
        0x70 => rem32(vs, false)?,
        0x71 => bin!(vs, I32, |a, b| a & b),
        0x72 => bin!(vs, I32, |a, b| a | b),
        0x73 => bin!(vs, I32, |a, b| a ^ b),
        0x74 => bin!(vs, I32, |a: i32, b: i32| a.wrapping_shl(b as u32)),
        0x75 => bin!(vs, I32, |a: i32, b: i32| a.wrapping_shr(b as u32)),
        0x76 => bin!(vs, I32, |a: i32, b| (a as u32).wrapping_shr(b as u32) as i32),
        0x77 => bin!(vs, I32, |a: i32, b: i32| a.rotate_left(b as u32 & 31)),
        0x78 => bin!(vs, I32, |a: i32, b: i32| a.rotate_right(b as u32 & 31)),
        _ => return Err(format!("wasm : op i32 0x{op:02x}")),
    }))
}

fn i64a(op: u8, vs: &mut Vec<V>) -> Result<V, String> {
    Ok(V::I64(match op {
        0x79 => pi!(vs, I64).leading_zeros() as i64,
        0x7a => pi!(vs, I64).trailing_zeros() as i64,
        0x7b => pi!(vs, I64).count_ones() as i64,
        0x7c => bin!(vs, I64, |a: i64, b: i64| a.wrapping_add(b)),
        0x7d => bin!(vs, I64, |a: i64, b: i64| a.wrapping_sub(b)),
        0x7e => bin!(vs, I64, |a: i64, b: i64| a.wrapping_mul(b)),
        0x7f => div64(vs, true)?,
        0x80 => div64(vs, false)?,
        0x81 => rem64(vs, true)?,
        0x82 => rem64(vs, false)?,
        0x83 => bin!(vs, I64, |a, b| a & b),
        0x84 => bin!(vs, I64, |a, b| a | b),
        0x85 => bin!(vs, I64, |a, b| a ^ b),
        0x86 => bin!(vs, I64, |a: i64, b: i64| a.wrapping_shl(b as u32)),
        0x87 => bin!(vs, I64, |a: i64, b: i64| a.wrapping_shr(b as u32)),
        0x88 => bin!(vs, I64, |a: i64, b| (a as u64).wrapping_shr(b as u32) as i64),
        0x89 => bin!(vs, I64, |a: i64, b: i64| a.rotate_left(b as u32 & 63)),
        0x8a => bin!(vs, I64, |a: i64, b: i64| a.rotate_right(b as u32 & 63)),
        _ => return Err(format!("wasm : op i64 0x{op:02x}")),
    }))
}

/// i32 div — traps: /0 and `i32::MIN / -1`.
fn div32(vs: &mut Vec<V>, signed: bool) -> Result<i32, String> {
    let (b, a) = (pi!(vs, I32), pi!(vs, I32));
    if b == 0 {
        return Err(juv_rt::terr!("wasm: division by zero", "wasm : division par zéro"));
    }
    if signed && a == i32::MIN && b == -1 {
        return Err(juv_rt::terr!("wasm: division overflow", "wasm : débordement division"));
    }
    Ok(if signed { a.wrapping_div(b) } else { (a as u32 / b as u32) as i32 })
}

fn rem32(vs: &mut Vec<V>, signed: bool) -> Result<i32, String> {
    let (b, a) = (pi!(vs, I32), pi!(vs, I32));
    if b == 0 {
        return Err(juv_rt::terr!("wasm: division by zero", "wasm : division par zéro"));
    }
    Ok(if signed { a.wrapping_rem(b) } else { (a as u32 % b as u32) as i32 })
}

fn div64(vs: &mut Vec<V>, signed: bool) -> Result<i64, String> {
    let (b, a) = (pi!(vs, I64), pi!(vs, I64));
    if b == 0 {
        return Err(juv_rt::terr!("wasm: division by zero", "wasm : division par zéro"));
    }
    if signed && a == i64::MIN && b == -1 {
        return Err(juv_rt::terr!("wasm: division overflow", "wasm : débordement division"));
    }
    Ok(if signed { a.wrapping_div(b) } else { (a as u64 / b as u64) as i64 })
}

fn rem64(vs: &mut Vec<V>, signed: bool) -> Result<i64, String> {
    let (b, a) = (pi!(vs, I64), pi!(vs, I64));
    if b == 0 {
        return Err(juv_rt::terr!("wasm: division by zero", "wasm : division par zéro"));
    }
    Ok(if signed { a.wrapping_rem(b) } else { (a as u64 % b as u64) as i64 })
}

/// Numeric dispatch by `Op` variant (type carried by `o`).
pub fn num(o: &Op, vs: &mut Vec<V>) -> Result<(), String> {
    let v = match o {
        Op::I32(0x45) => V::I32((pi!(vs, I32) == 0) as i32),
        Op::I32(c @ 0x46..=0x4f) => {
            let b = pi!(vs, I32) as i64;
            V::I32(cmp(c - 0x45, pi!(vs, I32) as i64, b))
        }
        Op::I32(c) => i32a(*c, vs)?,
        Op::I64(0x50) => V::I32((pi!(vs, I64) == 0) as i32),
        Op::I64(c @ 0x51..=0x5a) => {
            let b = pi!(vs, I64);
            V::I32(cmp(c - 0x50, pi!(vs, I64), b))
        }
        Op::I64(c) => i64a(*c, vs)?,
        Op::F32(c) => super::num2::f32op(*c, vs)?,
        Op::F64(c) => super::num2::f64op(*c, vs)?,
        _ => return Err("wasm : numérique inattendu".into()),
    };
    vs.push(v);
    Ok(())
}
