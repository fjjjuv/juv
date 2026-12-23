//! Module entry points — two passes: collect defs, then run top-level stmts.

use super::*;

pub fn run_module(g: &Graph, root: NodeId) -> Result<(), EvalError> {
    let g = &*g;
    std::thread::scope(|s| {
        std::thread::Builder::new()
            .stack_size(512 * 1024 * 1024)
            .spawn_scoped(s, || run_module_inner(g, root, &crate::rt::Rt::new()))
            .expect("spawn évaluateur")
            .join()
            .unwrap_or_else(|_| {
                Err(EvalError::new("panique interne de l'évaluateur", 0))
            })
    })
}

/// `juv run f.juv` — import pre-pass (loads files into the
/// graph BEFORE eval: lib fns collected), then execution.
/// `base` = répertoire du fichier principal.
pub fn run_module_at(
    g: &mut Graph,
    root: NodeId,
    base: &std::path::Path,
) -> Result<(), EvalError> {
    let mut rt = crate::rt::Rt::new();
    // Resolve top-level imports already lowered into the graph
    if let NodeKind::Module(stmts) = g.kind(root).clone() {
        for &s in &stmts {
            let path = match g.kind(s) {
                NodeKind::Import { path, .. }
                | NodeKind::FromImport { path, .. } => path,
                _ => continue,
            };
            let p = path.clone();
            crate::imports::resolve_path(g, base, &p, &mut rt.roots, 0)?;
        }
    }
    let rt = &rt;
    let g = &*g;
    std::thread::scope(|s| {
        // Hot re-crystal watcher (I-7) — fns crossing HOT
        // during this run compiled in the background (`g` read-only,
        // native registries under Mutex). Armed only if `.gspdb`.
        if crate::traces::proofs_on() && crate::cgen_hot::armed() {
            std::thread::Builder::new()
                .stack_size(256 * 1024 * 1024)
                .spawn_scoped(s, || crate::cgen_hot::watch(g))
                .expect("spawn watcher cristal");
        }
        let r = std::thread::Builder::new()
            .stack_size(512 * 1024 * 1024)
            .spawn_scoped(s, || run_module_inner(g, root, rt))
            .expect("spawn évaluateur")
            .join()
            .unwrap_or_else(|_| {
                Err(EvalError::new("panique interne de l'évaluateur", 0))
            });
        crate::cgen_hot::stop();
        r
    })
}

pub(crate) fn run_module_inner(
    g: &Graph,
    root: NodeId,
    rt: &crate::rt::Rt,
) -> Result<(), EvalError> {
    crate::init_parallelism();
    install_gpu_hooks();
    let fns = collect_fns(g);
    let resolve = build_resolve(g, &fns);
    let ctx = Ctx { g, fns: &fns, resolve: &resolve, rt };
    let env = Env::root();
    register_fn_values(&env, g, &fns);
    run_module_body(&ctx, &env, root)
}

/// Module body: `on_start` hook (if defined — emitted by the
/// launcher BEFORE the body; `on_pause`/`on_resume` come from
/// generated mobile launchers) then execution (VM if the body fits
/// the compilable subset, else interpreter).
/// Shared by `run_module*` and `appsession` (M9 native apps).
pub(crate) fn run_module_body(
    ctx: &Ctx,
    env: &Env,
    root: NodeId,
) -> Result<(), EvalError> {
    if let Some(f @ (Value::Func(_) | Value::Closure(_))) = env.get("on_start") {
        call_fn(ctx, env, f, Vec::new(), 0)?;
    }
    if let NodeKind::Module(stmts) = ctx.g.kind(root) {
        // VM: the module body is compiled as a pseudo-fn
        // (variables = globals via StoreG/NextG; statements outside
        // the subset → Interp → interpreter on demand).
        let run = if crate::vm::enabled() {
            crate::vmg::compile_module(ctx, env, stmts).map(|c| {
                crate::vm::run_compiled(
                    ctx,
                    env,
                    // Fuite volontaire (1/module — cache `Compiled`
                    // lives as long as the process, flatten call
                    // exige `&'static`).
                    Box::leak(Box::new(c)),
                    &[],
                    0,
                )
                .map(|v| Flow::Normal(v))
            })
        } else {
            None
        };
        let fl = match run {
            Some(r) => r,
            None => run_block(ctx, env, stmts),
        }
        .map_err(|e| {
            // `x?` sentinel reaching top-level: no enclosing
            if e.propagate { EvalError::new(juv_rt::terr!("? outside function", "? hors fonction"), e.line) } else { e }
        })?;
        match fl {
            Flow::Normal(_) => {}
            Flow::Return(_) | Flow::TailCall(_) => {
                return Err(EvalError::new(juv_rt::terr!("return outside function", "return hors fonction"), 0))
            }
            Flow::Break | Flow::Continue => {
                return Err(EvalError::new(juv_rt::terr!("break/continue outside loop", "break/continue hors boucle"), 0))
            }
        }
    }
    if ctx.rt.yields_len() > 0 {
        return Err(EvalError::new(juv_rt::terr!("yield outside function", "yield hors fonction"), 0));
    }
    Ok(())
}

