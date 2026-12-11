//! CUDA — `jv_dot`/`jv_dotd` matmul: 1 thread / output
//! element (naive, correct everywhere — tiling = future optimization).

use super::cud::{self, CuDev};
use std::ffi::c_void;

fn bytes<T>(v: &[T]) -> &[u8] {
    unsafe {
        std::slice::from_raw_parts(
            v.as_ptr() as *const u8,
            std::mem::size_of_val(v),
        )
    }
}

fn unbytes<T: Copy>(v: &[u8]) -> Vec<T> {
    unsafe {
        std::slice::from_raw_parts(
            v.as_ptr() as *const T,
            v.len() / std::mem::size_of::<T>(),
        )
        .to_vec()
    }
}

/// `a`(m·k) × `b`(k·n) → `m·n` — u64 params (m,k,n).
fn dot<T: Copy>(
    dv: &CuDev,
    name: &str,
    a: &[T],
    m: usize,
    k: usize,
    b: &[T],
    n: usize,
    es: usize,
) -> Option<Vec<T>> {
    if a.len() != m * k || b.len() != k * n || m * n == 0 {
        return None;
    }
    let (m64, k64, n64) = (m as u64, k as u64, n as u64);
    let v = cud::run(
        dv,
        name,
        &[bytes(a), bytes(b)],
        m * n * es,
        &[
            &m64 as *const u64 as *const c_void,
            &k64 as *const u64 as *const c_void,
            &n64 as *const u64 as *const c_void,
        ],
        m * n,
    )?;
    Some(unbytes::<T>(&v))
}

/// f64 — `cops::t64_ok`.
pub fn dot64(
    a: &[f64],
    m: usize,
    k: usize,
    b: &[f64],
    n: usize,
) -> Option<Vec<f64>> {
    let dv = cud::dv()?;
    if !super::cops::t64_ok() {
        return None;
    }
    dot(dv, "jv_dotd", a, m, k, b, n, 8)
}
