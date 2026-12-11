//! Reusable thread pool (M2) — replaces `thread::scope` which
//! spawned ONE fresh thread per `a + b` branch evaluated in parallel.
//!
//! Workers sleeping on a shared channel; each job carries its own
//! result channel. The pool is GLOBAL (stateless machinery — all
//! user state lives in `Rt`, per-run) and lazy: created at the
//! first `submit`, never destroyed (daemon threads, harmless).
//!
//! `submit_scoped` is unsafe: the closure borrows `&Ctx`/`&Env` with
//! the caller's lifetime — guaranteed because the caller `recv()`s
//! (blocking until job end) BEFORE returning, cf. `eval_par`.

use crate::error::EvalError;
use crate::value::Value;
use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::{Mutex, OnceLock};
use std::sync::Arc;

type Job = Box<dyn FnOnce() + Send>;
type Res = Result<Value, EvalError>;

struct Pool {
    tx: Sender<Job>,
    /// Submitted jobs not yet finished — saturation → run inline
    /// (else deadlock: workers blocked waiting for their sub-jobs).
    pending: std::sync::atomic::AtomicUsize,
    n_workers: usize,
    // Receiver partagé : std channel = mono-consommateur → Mutex.
    _workers: Vec<std::thread::JoinHandle<()>>,
}

static POOL: OnceLock<Pool> = OnceLock::new();

fn pool() -> &'static Pool {
    POOL.get_or_init(|| {
        let n = std::thread::available_parallelism()
            .map(|n| n.get())
            .unwrap_or(4)
            .max(2);
        let (tx, rx) = channel::<Job>();
        let rx = Arc::new(Mutex::new(rx));
        let mut workers = Vec::with_capacity(n);
        for _ in 0..n {
            let rx = rx.clone();
            let h = std::thread::Builder::new()
                // same stack as the main eval thread (recursion)
                .stack_size(128 * 1024 * 1024)
                .spawn(move || loop {
                    let job = rx.lock().unwrap().recv();
                    match job {
                        Ok(j) => j(),
                        Err(_) => break, // channel closed → end
                    }
                })
                .expect("spawn pool worker");
            workers.push(h);
        }
        Pool {
            tx,
            pending: std::sync::atomic::AtomicUsize::new(0),
            n_workers: n,
            _workers: workers,
        }
    })
}

/// Submits a `'env` job to the pool — DANGER: the caller must consume
/// the `Receiver` before letting the captured borrows die.
/// `None` = pool saturated: the caller evaluates the job inline (avoids
/// deadlock by starvation on nested jobs).
pub(crate) unsafe fn submit_scoped<F>(f: F) -> Option<Receiver<Res>>
where
    F: FnOnce() -> Res + Send,
{
    use std::sync::atomic::Ordering::Relaxed;
    let p = pool();
    if p.pending.load(Relaxed) >= p.n_workers {
        return None; // all workers busy → local execution
    }
    let (tx_r, rx_r) = channel::<Res>();
    p.pending.fetch_add(1, Relaxed);
    let pending: &'static std::sync::atomic::AtomicUsize = &p.pending;
    let job: Box<dyn FnOnce() + Send + '_> = Box::new(move || {
        let r = f();
        let _ = tx_r.send(r);
        pending.fetch_sub(1, Relaxed);
    });
    // The lifetime is guaranteed by the caller's blocking recv().
    let job = unsafe {
        std::mem::transmute::<
            Box<dyn FnOnce() + Send + '_>,
            Box<dyn FnOnce() + Send + 'static>,
        >(job)
    };
    let _ = p.tx.send(job);
    Some(rx_r)
}
