//! FFI dispatch — calls the function pointer on i64 args
//! (universal ABI: floats = bit-patterns, lists = pointers to
//! `[err|len|cap|data]` buffers). Arity 0..=8 by transmutation.

use crate::native::NATIVES;

// Last `juv_err` raised in native code (M6 contracts:
// 3 = `requires`, 4 = `ensures`). Read then reset to 0 by `last_err`.
thread_local! {
    static LAST_ERR: std::cell::Cell<i64> = const { std::cell::Cell::new(0) };
}

pub fn last_err() -> i64 {
    LAST_ERR.with(|c| c.replace(0))
}

/// Post-call: reads `juv_err` if the lib exports `juv_get_err`.
fn post(err: usize, r: i64) -> i64 {
    if err != 0 {
        let e = unsafe {
            std::mem::transmute::<_, extern "C" fn() -> i64>(err)()
        };
        LAST_ERR.with(|c| c.set(e));
    }
    r
}

/// Native call on args already converted to i64 (bits/pointers):
/// `Some(i64)` = raw result (reinterpret per `native_sig().1`).
/// `None` if arity outside 0..=8 → the interpreter takes over.
/// The registry lock is RELEASED before the call: a foreign
/// lib may call Juv back (`cb.rs` callbacks) → re-enter
/// `native_sig` during the call — holding the lock = deadlock.
pub fn call(name: &str, args: &[i64]) -> Option<i64> {
    let (ptr, arr, arity, err) = {
        let g = NATIVES.lock().unwrap();
        let (map, _) = g.as_ref()?;
        let n = map.get(name)?;
        (n.ptr, n.arr, n.arity, n.err)
    }; // lock released — safe reentrant callback
    if arity != args.len() || (!arr && args.len() > 8) {
        return None;
    }
    // Arity >8 (codegen): `f(int64_t* a)` — array pointer.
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
        // C ABI: params beyond the real arity are ignored.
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
