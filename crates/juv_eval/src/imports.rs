//! `import` evaluation — building a module's env and
//! binding the `Value::Module` in the importing env.
//!
//! State lives in `crate::rt::Rt` (per execution); the loading
//! pre-pass is in `imports_resolve.rs`.

use crate::env::Env;
use crate::error::EvalError;
use crate::eval_expr::Ctx;
use crate::eval_stmt::{register_fn_values, run_block};
use crate::value::Value;
use juv_gsp::{NodeId, NodeKind};

pub use crate::imports_resolve::{bind_name, resolve_imports, resolve_path};

/// Builds (or fetches) a module's env: fresh env + top-level
/// defs + top-level execution (once — cached by NodeId).
pub fn build_module_env(
    ctx: &Ctx,
    root: NodeId,
    line: u32,
) -> Result<u32, EvalError> {
    if let Some(i) = ctx.rt.built_of(root) {
        return Ok(i);
    }
    let env = Env::root();
    register_fn_values(&env, ctx.g, &[]); // builtins visible in the module
    let NodeKind::Module(stmts) = ctx.g.kind(root) else {
        return Err(EvalError::new(juv_rt::terr!("import: invalid root", "import : racine invalide"), line));
    };
    for &s in stmts {
        if let NodeKind::FnDef { name, .. } = ctx.g.kind(s) {
            // Résolution PAR NŒUD (deux modules peuvent définir `f`)
            if let Some(i) = crate::eval_stmt::fn_index_of(ctx, s) {
                env.set(name, Value::Func(i));
                // Portée lexicale : fn du module → env du module
                ctx.rt.set_home(i, &env);
            }
        }
    }
    // Register the env BEFORE top-level: breaks import
    // cycles (partially initialized module, like Python).
    let idx = ctx.rt.push_module(env.clone());
    ctx.rt.mark_built(root, idx);
    // Top-level exécuté UNE fois (imports, assigns, effets)
    run_block(ctx, &env, stmts)?;
    Ok(idx)
}

/// `from "p" import a, b` — binds the module's members in the env.
pub fn eval_from_import(
    ctx: &Ctx,
    env: &Env,
    path: &str,
    names: &[String],
    line: u32,
) -> Result<(), EvalError> {
    let root = ctx.rt.roots.get(path).copied().ok_or_else(|| {
        EvalError::new(juv_rt::terr!("module '{path}' unresolved at pre-pass", "module '{path}' non résolu à la pré-passe"), line)
    })?;
    let idx = build_module_env(ctx, root, line)?;
    let menv = ctx.rt.env_of(idx).unwrap();
    for n in names {
        let v = menv.get(n).ok_or_else(|| {
            EvalError::new(juv_rt::terr!("'{path}' has no member '{n}'", "'{path}' sans membre '{n}'"), line)
        })?;
        env.set(n, v);
    }
    Ok(())
}

/// Evaluates `import "p" [as n]`: binds `Value::Module(idx)` under `n`.
pub fn eval_import(
    ctx: &Ctx,
    env: &Env,
    path: &str,
    alias: &Option<String>,
    line: u32,
) -> Result<(), EvalError> {
    let name = bind_name(path, alias);
    let root = ctx.rt.roots.get(path).copied().ok_or_else(|| {
        EvalError::new(juv_rt::terr!("module '{path}' unresolved at pre-pass", "module '{path}' non résolu à la pré-passe"), line)
    })?;
    let idx = build_module_env(ctx, root, line)?;
    env.set(&name, Value::Module(idx));
    Ok(())
}
