//! Callbacks Juv→C (B8 suite) : un `Value::Func`/`Closure` passé
//! en arg d'un `foreign` est marshalisé en adresse de trampoline
//! `extern "C" fn(i64) -> i64` — le lib C rappelle Juv par simple
//! pointeur de fonction. **8 slots** partagés, libérés en fin
//! d'appel `foreign` : le pointeur n'est valable QUE pendant
//! l'appel (usage synchrone — pas de callback stocké).

use crate::eval_expr::Ctx;
use crate::value::Value;
use std::sync::Mutex;

struct CbReg {
    ctx: usize, // &Ctx — vit pendant tout l'appel foreign
    env: crate::env::Env,
    val: Value,
}

const NONE: Option<CbReg> = None;
static CBS: Mutex<[Option<CbReg>; 8]> = Mutex::new([NONE; 8]);

macro_rules! tramp {
    ($n:ident, $i:literal) => {
        unsafe extern "C" fn $n(x: i64) -> i64 {
            invoke($i, x)
        }
    };
}
tramp!(cb0, 0);
tramp!(cb1, 1);
tramp!(cb2, 2);
tramp!(cb3, 3);
tramp!(cb4, 4);
tramp!(cb5, 5);
tramp!(cb6, 6);
tramp!(cb7, 7);

const TRAMPS: [unsafe extern "C" fn(i64) -> i64; 8] =
    [cb0, cb1, cb2, cb3, cb4, cb5, cb6, cb7];

/// Enregistre `v` en slot ; rend `(slot, adresse trampoline)`
/// ou `None` si les 8 slots sont pris.
pub fn register(
    ctx: &Ctx,
    env: &crate::env::Env,
    v: &Value,
) -> Option<(usize, i64)> {
    let mut g = CBS.lock().ok()?;
    let ix = g.iter().position(|s| s.is_none())?;
    g[ix] = Some(CbReg {
        ctx: ctx as *const Ctx as usize,
        env: env.clone(),
        val: v.clone(),
    });
    Some((ix, TRAMPS[ix] as usize as i64))
}

/// Libère le slot après l'appel `foreign`.
pub fn release(ix: usize) {
    if let Ok(mut g) = CBS.lock() {
        g[ix] = None;
    }
}

/// C → Juv : retrouve la fn du slot, l'appelle avec `Int(x)` —
/// Int/Bool/Float-bits re-marshalés en i64, le reste → 0.
/// Erreur Juv (exception…) → 0 (les erreurs ne franchissent pas
/// l'ABI — documenté `foreign` côté cahier).
pub fn invoke(ix: usize, x: i64) -> i64 {
    let (ctx, env, v) = match CBS.lock() {
        Ok(g) => match &g[ix] {
            Some(r) => (
                unsafe { &*(r.ctx as *const Ctx) },
                r.env.clone(),
                r.val.clone(),
            ),
            None => return 0,
        },
        Err(_) => return 0,
    };
    match crate::eval_stmt::call_fn(ctx, &env, v, vec![Value::Int(x)], 0) {
        Ok(Value::Int(i)) => i,
        Ok(Value::Bool(b)) => b as i64,
        Ok(Value::Float(f)) => f.to_bits() as i64,
        _ => 0,
    }
}
