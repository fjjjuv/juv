//! M9 — session applicative persistante (apps natives embarquées) :
//! the `main` module is loaded and its body executed on a
//! dedicated thread, then the context stays ALIVE to receive
//! lifecycle hooks (`on_pause`/`on_resume`/`on_usb`/…) emitted by the
//! native launcher — that's what a "Juv app" is. Consumed by `juv_ffi`.

use std::path::Path;
use std::sync::mpsc;
use std::thread;

use juv_gsp::{Graph, NodeKind};

use crate::env::Env;
use crate::error::EvalError;
use crate::eval_expr::Ctx;
use crate::eval_stmt::{
    build_resolve, call_fn, collect_fns_pub, install_gpu_hooks,
    register_fn_values, run_module_body,
};
use crate::value::Value;

/// Session applicative vivante : `hook()` émet un événement de cycle
/// hooks to the app thread; `stop()`/`drop` shut it down.
pub struct AppSession {
    tx: mpsc::Sender<String>,
}

impl AppSession {
    /// Starts the app `dir/main` on a dedicated thread: parse, imports,
    /// fn registration, `on_start` + module body, then the
    /// hook pump. Returns as soon as boot succeeded — errors
    /// de chargement/compil remontent en `Err` immédiatement.
    pub fn start(dir: &Path, main: &str) -> Result<Self, EvalError> {
        let dir = dir.to_path_buf();
        let main = main.to_string();
        let (tx, rx) = mpsc::channel::<String>();
        let (bt, br) = mpsc::channel::<Result<(), EvalError>>();
        thread::Builder::new()
            .stack_size(512 * 1024 * 1024)
            .spawn(move || match app_boot(&dir, &main) {
                Ok((ctx, env)) => {
                    let _ = bt.send(Ok(()));
                    app_loop(&ctx, &env, &rx);
                }
                Err(e) => {
                    let _ = bt.send(Err(e));
                }
            })
            .map_err(|e| EvalError::new(format!("spawn app : {e}"), 0))?;
        br.recv()
            .map_err(|_| EvalError::new("session app morte au boot", 0))?
            .map(|()| Self { tx })
    }

    /// Emits a lifecycle hook — no-op if the module doesn't
    /// define a function of that name (optional hook by design).
    pub fn hook(&self, name: &str) {
        let _ = self.tx.send(name.to_string());
    }

    /// Clean stop: pulls the app thread out of its hook pump.
    pub fn stop(&self) {
        let _ = self.tx.send("__quit".to_string());
    }
}

impl Drop for AppSession {
    fn drop(&mut self) {
        self.stop();
    }
}

/// Loads the app: source → graph → imports → `'static` context
/// (intentional leaks: a session lives as long as the host process),
/// then runs the body (`on_start` included) before handing back.
fn app_boot(dir: &Path, main: &str) -> Result<(Ctx<'static>, Env), EvalError> {
    let p = dir.join(main);
    let src = std::fs::read_to_string(&p)
        .map_err(|e| EvalError::new(format!("{} : {e}", p.display()), 0))?;
    let module = juv_syntax::parse_source(&src)
        .map_err(|e| EvalError::new(format!("{e:?}"), 0))?;
    let mut g = Graph::new();
    let fi = g.file_idx(&p.to_string_lossy());
    let root = juv_gsp::lower_module_at(&mut g, &module, fi);
    let mut rt = crate::rt::Rt::new();
    // Pré-passe d'imports — miroir de `run_module_at`.
    if let NodeKind::Module(stmts) = g.kind(root).clone() {
        for &st in &stmts {
            let path = match g.kind(st) {
                NodeKind::Import { path, .. } | NodeKind::FromImport { path, .. } => path,
                _ => continue,
            };
            let pa = path.clone();
            crate::imports::resolve_path(&mut g, dir, &pa, &mut rt.roots, 0)?;
        }
    }
    crate::init_parallelism();
    install_gpu_hooks();
    let g: &'static Graph = Box::leak(Box::new(g));
    let rt: &'static crate::rt::Rt = Box::leak(Box::new(rt));
    let fns: &'static [crate::value::FnDef] =
        Box::leak(collect_fns_pub(g).into_boxed_slice());
    let resolve = Box::leak(Box::new(build_resolve(g, fns)));
    let ctx = Ctx { g, fns, resolve, rt };
    let env = Env::root();
    register_fn_values(&env, g, fns);
    run_module_body(&ctx, &env, root)?; // on_start + corps du module
    Ok((ctx, env))
}

/// Hook pump: blocks on the channel — each message calls the
/// same-named Juv function if the module defines it (errors → stderr,
/// never fatal: a hook must not kill the host app).
fn app_loop(ctx: &Ctx, env: &Env, rx: &mpsc::Receiver<String>) {
    while let Ok(h) = rx.recv() {
        if h == "__quit" {
            break;
        }
        if let Some(f @ (Value::Func(_) | Value::Closure(_))) = env.get(&h) {
            if let Err(e) = call_fn(ctx, env, f, Vec::new(), 0) {
                eprintln!("[juv] hook {h} : {e}");
            }
        }
    }
}
