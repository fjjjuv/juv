//! Pool de threads réutilisable (M2) — remplace `thread::scope` qui
//! spawnait UN thread neuf par branche `a + b` évaluée en parallèle.
//!
//! Workers dormants sur un canal partagé ; chaque job porte son propre
//! canal de résultat. Le pool est GLOBAL (machinerie sans état — tout
//! l'état utilisateur vit dans `Rt`, par-run) et paresseux : créé au
//! premier `submit`, jamais détruit (threads daemon, inoffensifs).
//!
//! `submit_scoped` est unsafe : la closure emprunte `&Ctx`/`&Env` avec
//! la durée de vie de l'appelant — garantie car l'appelant fait `recv()`
//! (bloquant jusqu'à fin du job) AVANT de retourner, cf. `eval_par`.

use crate::error::EvalError;
use crate::value::Value;
use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::{Mutex, OnceLock};
use std::sync::Arc;

type Job = Box<dyn FnOnce() + Send>;
type Res = Result<Value, EvalError>;

struct Pool {
    tx: Sender<Job>,
    /// Jobs soumis pas encore terminés — saturation → run inline
    /// (sinon deadlock : workers bloqués à attendre leurs sous-jobs).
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
                // même pile que le thread d'éval principal (récursion)
                .stack_size(128 * 1024 * 1024)
                .spawn(move || loop {
                    let job = rx.lock().unwrap().recv();
                    match job {
                        Ok(j) => j(),
                        Err(_) => break, // canal fermé → fin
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

/// Soumet un job `'env` au pool — DANGER : l'appelant doit consommer
/// le `Receiver` avant de laisser mourir les emprunts capturés.
/// `None` = pool saturé : l'appelant évalue le job inline (évite le
/// deadlock par starvation sur jobs imbriqués).
pub(crate) unsafe fn submit_scoped<F>(f: F) -> Option<Receiver<Res>>
where
    F: FnOnce() -> Res + Send,
{
    use std::sync::atomic::Ordering::Relaxed;
    let p = pool();
    if p.pending.load(Relaxed) >= p.n_workers {
        return None; // tous les workers occupés → exécution locale
    }
    let (tx_r, rx_r) = channel::<Res>();
    p.pending.fetch_add(1, Relaxed);
    let pending: &'static std::sync::atomic::AtomicUsize = &p.pending;
    let job: Box<dyn FnOnce() + Send + '_> = Box::new(move || {
        let r = f();
        let _ = tx_r.send(r);
        pending.fetch_sub(1, Relaxed);
    });
    // La durée de vie est garantie par le recv() bloquant de l'appelant.
    let job = unsafe {
        std::mem::transmute::<
            Box<dyn FnOnce() + Send + '_>,
            Box<dyn FnOnce() + Send + 'static>,
        >(job)
    };
    let _ = p.tx.send(job);
    Some(rx_r)
}
