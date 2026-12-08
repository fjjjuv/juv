//! Tenseurs **async** (T4b) — `n_add_async`/`n_mul_async` rendent
//! un jeton `Int`, `n_await` attend le fence. Sans GPU le calcul
//! CPU part immédiatement et le jeton pointe sur le résultat prêt
//! (sémantique identique — l'async est transparent).

use crate::rt_value::RtValue;
use crate::tensaux as tx;
use std::sync::Mutex;

enum JobV {
    /// Calcul terminé (palier CPU — déjà résolu).
    Ready(Result<RtValue, String>),
    /// Jeton fence GPU + forme de sortie à reconstruire.
    Gpu(u64, Vec<usize>),
}

static JOBS: Mutex<Vec<Option<JobV>>> = Mutex::new(Vec::new());

/// `o[i] = a[i] OP b[i]` async → `Int` jeton (pour `n_await`).
pub fn ew_async(a: &RtValue, b: &RtValue, mul: bool) -> Result<RtValue, String> {
    if !matches!((a, b), (RtValue::List(_), RtValue::List(_))) {
        return Err("n_*_async(t, t) attendu".into());
    }
    let (sa, sb) = (tx::shape(a), tx::shape(b));
    if sa != sb || sa.is_empty() {
        return Err("n_*_async : formes incompatibles".into());
    }
    // GPU dispo → soumission non-bloquante, jeton fence.
    if let Some(hk) = super::tensns::hooks() {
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
    // Palier CPU : calcule tout de suite, jeton → résultat prêt.
    push(JobV::Ready(crate::tensops::ew(a, b, mul)))
}

/// `n_await(h)` — attend le fence (GPU) ou rend la valeur prête
/// (CPU). Jeton inconnu → erreur FR.
pub fn await_j(h: i64) -> Result<RtValue, String> {
    let j = {
        let mut t = JOBS.lock().map_err(|_| "jobs verrouillés")?;
        t.get_mut(h as usize)
            .and_then(Option::take)
            .ok_or_else(|| format!("jeton {h} inconnu"))?
    };
    match j {
        JobV::Ready(r) => r,
        JobV::Gpu(tok, sa) => {
            let Some(hk) = super::tensns::hooks() else {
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
