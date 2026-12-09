//! M9 — session applicative persistante (apps natives embarquées) :
//! le module `main` est chargé et son corps exécuté sur un thread
//! dédié, puis le contexte reste VIVANT pour recevoir les hooks de
//! cycle de vie (`on_pause`/`on_resume`/`on_usb`/…) émis par le
//! lanceur natif — c'est ça, une « app Juv ». Consommé par `juv_ffi`.

use std::path::Path;
use std::sync::mpsc;
use std::thread;

use juv_gsp::{lower_module, Graph, NodeKind};

use crate::env::Env;
use crate::error::EvalError;
use crate::eval_expr::Ctx;
use crate::eval_stmt::{
    build_resolve, call_fn, collect_fns_pub, install_gpu_hooks,
    register_fn_values, run_module_body,
};
use crate::value::Value;

/// Session applicative vivante : `hook()` émet un événement de cycle
/// de vie vers le thread applicatif ; `stop()`/`drop` l'arrêtent.
pub struct AppSession {
    tx: mpsc::Sender<String>,
}

impl AppSession {
    /// Démarre l'app `dir/main` sur un thread dédié : parse, imports,
    /// enregistrement des fns, `on_start` + corps du module, puis la
    /// pompe à hooks. Retourne dès que le boot a réussi — les erreurs
    /// de chargement/compil remontent en `Err` immédiatement.
    pub fn start(dir: &Path, main: &str) -> Result<Self, EvalError> {
        let dir = dir.to_path_buf();
        let main = main.to_string();
        let (tx, rx) = mpsc::channel::<String>();
        let (bt, br) = mpsc::channel::<Result<(), EvalError>>();
        thread::Builder::new()
            .stack_size(128 * 1024 * 1024)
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

    /// Émet un hook de cycle de vie — no-op si le module ne définit
    /// pas une fonction de ce nom (hook optionnel par conception).
    pub fn hook(&self, name: &str) {
        let _ = self.tx.send(name.to_string());
    }

    /// Arrêt propre : sort le thread applicatif de sa pompe à hooks.
    pub fn stop(&self) {
        let _ = self.tx.send("__quit".to_string());
    }
}

impl Drop for AppSession {
    fn drop(&mut self) {
        self.stop();
    }
}

/// Charge l'app : source → graphe → imports → contexte `'static`
/// (fuites assumées : une session vit autant que le processus hôte),
/// puis exécute le corps (`on_start` inclus) avant de rendre la main.
fn app_boot(dir: &Path, main: &str) -> Result<(Ctx<'static>, Env), EvalError> {
    let p = dir.join(main);
    let src = std::fs::read_to_string(&p)
        .map_err(|e| EvalError::new(format!("{} : {e}", p.display()), 0))?;
    let module = juv_syntax::parse_source(&src)
        .map_err(|e| EvalError::new(format!("{e:?}"), 0))?;
    let mut g = Graph::new();
    let root = lower_module(&mut g, &module);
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

/// Pompe à hooks : bloque sur le canal — chaque message appelle la
/// fonction Juv du même nom si le module la définit (erreurs → stderr,
/// jamais fatales : un hook ne doit pas tuer l'app hôte).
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
