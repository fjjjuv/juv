//! Dispatch FFI — appelle le pointeur de fonction sur des args i64
//! (ABI universelle : floats = bit-patterns, listes = pointeurs sur
//! buffers `[err|len|cap|data]`). Arité 0..=8 par transmutation.

use crate::native::NATIVES;

/// Appel natif sur args déjà convertis en i64 (bits/pointeurs) :
/// `Some(i64)` = résultat brut (à réinterpréter selon `native_sig().1`).
/// `None` si arité hors 0..=8 → l'interpréteur reprend la main.
pub fn call(name: &str, args: &[i64]) -> Option<i64> {
    let g = NATIVES.lock().unwrap();
    let (map, _) = g.as_ref()?;
    let n = map.get(name)?;
    if n.arity != args.len() || (!n.arr && args.len() > 8) {
        return None;
    }
    // Arité >8 (codegen) : `f(int64_t* a)` — pointeur tableau.
    if n.arr {
        return unsafe {
            Some(std::mem::transmute::<_, extern "C" fn(*const i64) -> i64>(
                n.ptr,
            )(args.as_ptr()))
        };
    }
    Some(dispatch(n.ptr, args))
}

fn dispatch(p: usize, a: &[i64]) -> i64 {
    type F = extern "C" fn(i64, i64, i64, i64, i64, i64, i64, i64) -> i64;
    unsafe {
        let f: F = std::mem::transmute(p);
        // ABI C : les params au-delà de l'arité réelle sont ignorés.
        let pad = |i: usize| a.get(i).copied().unwrap_or(0);
        match a.len() {
            0 => std::mem::transmute::<_, extern "C" fn() -> i64>(p)(),
            1 => std::mem::transmute::<_, extern "C" fn(i64) -> i64>(p)(a[0]),
            2 => std::mem::transmute::<_, extern "C" fn(i64, i64) -> i64>(p)(
                a[0], a[1],
            ),
            3 => std::mem::transmute::<_, extern "C" fn(i64, i64, i64) -> i64>(
                p,
            )(a[0], a[1], a[2]),
            _ => f(
                a[0],
                a[1],
                a[2],
                a[3],
                pad(4),
                pad(5),
                pad(6),
                pad(7),
            ),
        }
    }
}
