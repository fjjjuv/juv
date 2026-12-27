//! Tenseurs **async** (T4b) — `n_add_async`/`n_mul_async` rendent
//! an `Int` token, `n_await` waits the fence. Without GPU the
//! CPU computation starts immediately and the token points to the ready
//! result (identical semantics — async is transparent).

use crate::rt_value::RtValue;
use crate::tensaux as tx;
use std::sync::Mutex;

enum JobV {
    /// Completed computation (CPU stage — already resolved).
    Ready(Result<RtValue, String>),
    /// GPU fence token + output shape to rebuild.
    Gpu(u64, Vec<usize>),
}

static JOBS: Mutex<Vec<Option<JobV>>> = Mutex::new(Vec::new());

/// `o[i] = a[i] OP b[i]` async → `Int` token (for `n_await`).
pub fn ew_async(a: &RtValue, b: &RtValue, mul: bool) -> Result<RtValue, String> {
    if !matches!((a, b), (RtValue::List(_), RtValue::List(_))) {
        return Err(crate::terr!("n_*_async(t, t) expected", "n_*_async(t, t) attendu"));
    }
    let (sa, sb) = (tx::shape(a), tx::shape(b));
    if sa != sb || sa.is_empty() {
        return Err("n_*_async : formes incompatibles".into());
    }
    // GPU dispo → soumission non-bloquante, jeton fence.
    if let Some(hk) = super::tenshook::hooks() {
        let submit = hk.8;
        let (fa, fb) = (tx::flat(a), tx::flat(b));
        if let (Some(fa), Some(fb)) = (fa, fb) {
            if fa.len() == sa.iter().product::<usize>() && fa.len() == fb.len()
                && !fa.is_empty()
            {
                if let Some(tok) = submit(&fa, &fb, mul) {
                    return push(JobV::Gpu(tok, sa));
                }
            }
        }
    }
    // CPU stage: computes right away, token → ready result.
    push(JobV::Ready(crate::tensops::ew(a, b, mul)))
}

/// `n_await(h)` — waits the fence (GPU) or returns the ready
/// value (CPU). Unknown token → error.
pub fn await_j(h: i64) -> Result<RtValue, String> {
    let j = {
        let mut t = JOBS.lock().map_err(|_| "jobs verrouillés")?;
        t.get_mut(h as usize)
            .and_then(Option::take)
            .ok_or_else(|| crate::terr!("unknown token {h}", "jeton {h} inconnu"))?
    };
    match j {
        JobV::Ready(r) => r,
        JobV::Gpu(tok, sa) => {
            let Some(hk) = super::tenshook::hooks() else {
                return Err("hooks GPU absents".into());
            };
            match (hk.9)(tok) {
                Some(v) => Ok(tx::build_v(&sa, v)),
                None => Err("attente du calcul GPU échouée".into()),
            }
        }
    }
}

fn push(j: JobV) -> Result<RtValue, String> {
    let mut t = JOBS.lock().map_err(|_| "jobs verrouillés")?;
    if let Some(i) = t.iter().position(|x| x.is_none()) {
        t[i] = Some(j);
        return Ok(RtValue::Int(i as i64));
    }
    t.push(Some(j));
    Ok(RtValue::Int((t.len() - 1) as i64))
}
