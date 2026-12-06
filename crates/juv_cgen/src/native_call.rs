//! Dispatch FFI — appelle le pointeur de fonction sur des args i64
//! (ABI universelle : floats = bit-patterns, listes = pointeurs sur
//! buffers `[err|len|cap|data]`). Arité 0..=8 par transmutation.

use crate::native::NATIVES;

// Dernier `juv_err` relevé dans le code natif (contrats M6 :
// 3 = `requires`, 4 = `ensures`). Lu puis remis à 0 par `last_err`.
thread_local! {
    static LAST_ERR: std::cell::Cell<i64> = const { std::cell::Cell::new(0) };
}

pub fn last_err() -> i64 {
    LAST_ERR.with(|c| c.replace(0))
}

/// Post-appel : relève `juv_err` si la lib exporte `juv_get_err`.
fn post(err: usize, r: i64) -> i64 {
    if err != 0 {
        let e = unsafe {
            std::mem::transmute::<_, extern "C" fn() -> i64>(err)()
        };
        LAST_ERR.with(|c| c.set(e));
    }
    r
}

/// Appel natif sur args déjà convertis en i64 (bits/pointeurs) :
/// `Some(i64)` = résultat brut (à réinterpréter selon `native_sig().1`).
/// `None` si arité hors 0..=8 → l'interpréteur reprend la main.
/// Le verrou du registre est RELÂCHÉ avant l'appel : une lib
/// étrangère peut rappeler Juv (callbacks `cb.rs`) → réentrer
/// `native_sig` pendant l'appel — garder le verrou = deadlock.
pub fn call(name: &str, args: &[i64]) -> Option<i64> {
    let (ptr, arr, arity, err) = {
        let g = NATIVES.lock().unwrap();
        let (map, _) = g.as_ref()?;
        let n = map.get(name)?;
        (n.ptr, n.arr, n.arity, n.err)
    }; // verrou libéré — callback réentrant sûr
    if arity != args.len() || (!arr && args.len() > 8) {
        return None;
    }
    // Arité >8 (codegen) : `f(int64_t* a)` — pointeur tableau.
    if arr {
        return unsafe {
            Some(post(err, std::mem::transmute::<
                _,
                extern "C" fn(*const i64) -> i64,
            >(ptr)(args.as_ptr())))
        };
    }
    Some(post(err, dispatch(ptr, args)))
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
