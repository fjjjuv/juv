//! Évaluation des statements et exécution d'un module.
//!
//! Deux passes : (1) collecte des `def` dans la table de fonctions,
//! (2) exécution séquentielle des statements top-level.
//! Seul `seq` impose un ordre explicite ; les expressions internes
//! restent causalement parallélisables.

use crate::env::Env;
use crate::error::{EvalError, Flow};
use crate::eval_expr::{eval_expr, Ctx};
use crate::value::{FnDef, Value};
use juv_gsp::{Graph, NodeId, NodeKind};
use juv_rt::{call_builtin, BUILTINS};
use std::sync::Arc;

/// Exécute un module : collecte les fonctions, puis le top-level.
pub fn run_module(g: &Graph, root: NodeId) -> Result<(), EvalError> {
    crate::init_parallelism();
    let fns = collect_fns(g);
    let resolve = build_resolve(&fns);
    let ctx = Ctx { g, fns: &fns, resolve: &resolve };
    let env = Env::root();
    register_fn_values(&env, &fns);
    if let NodeKind::Module(stmts) = g.kind(root) {
        run_block(&ctx, &env, stmts)?;
    }
    Ok(())
}

/// Map nom → valeur pour fonctions et builtins : lookups lock-free
/// pendant l'évaluation parallèle (évite la contention sur le scope
/// global — chaque thread lit la map figée sans verrou).
pub(crate) fn build_resolve(
    fns: &[FnDef],
) -> std::collections::HashMap<String, Value> {
    let mut m = std::collections::HashMap::new();
    for (i, f) in fns.iter().enumerate() {
        m.insert(f.name.clone(), Value::Func(i as u32));
    }
    for b in juv_rt::BUILTINS {
        m.insert(b.to_string(), Value::Builtin(b));
    }
    m
}

/// Passe 1 : extrait tous les FnDef du graphe dans la table.
fn collect_fns(g: &Graph) -> Vec<FnDef> {
    collect_fns_pub(g)
}

/// Version pub pour `Session` (REPL).
pub(crate) fn collect_fns_pub(g: &Graph) -> Vec<FnDef> {
    let mut fns = Vec::new();
    for i in 0..g.len() {
        if let NodeKind::FnDef { name, params, body } = g.kind(i as NodeId) {
            fns.push(FnDef {
                name: name.clone(),
                params: params.clone(),
                body: Arc::from(body.as_slice()),
            });
        }
    }
    fns
}

/// Lie fonctions utilisateur et builtins dans le scope global.
pub(crate) fn register_fn_values(env: &Env, fns: &[FnDef]) {
    for (i, f) in fns.iter().enumerate() {
        env.set(&f.name, Value::Func(i as u32));
    }
    for b in BUILTINS {
        env.set(b, Value::Builtin(b));
    }
}

/// Exécute une suite de statements.
pub(crate) fn run_block(
    ctx: &Ctx,
    env: &Env,
    stmts: &[NodeId],
) -> Result<Flow, EvalError> {
    for &s in stmts {
        if let Flow::Return(v) = run_stmt(ctx, env, s)? {
            return Ok(Flow::Return(v));
        }
    }
    Ok(Flow::Normal)
}

fn run_stmt(ctx: &Ctx, env: &Env, id: NodeId) -> Result<Flow, EvalError> {
    let node = ctx.g.get(id);
    match &node.kind {
        NodeKind::FnDef { .. } => Ok(Flow::Normal), // déjà enregistrée
        NodeKind::Return(e) => Ok(Flow::Return(eval_expr(ctx, env, *e)?)),
        NodeKind::Assign { name, value, .. } => {
            let v = eval_expr(ctx, env, *value)?;
            env.assign(name, v);
            Ok(Flow::Normal)
        }
        NodeKind::ExprStmt(e) => {
            eval_expr(ctx, env, *e)?;
            Ok(Flow::Normal)
        }
        NodeKind::IndexAssign { target, index, value } => {
            run_index_assign(ctx, env, *target, *index, *value, node.line)
        }
        NodeKind::Seq { body } => run_block(ctx, env, body),
        NodeKind::If { arms, else_ } => run_if(ctx, env, arms, else_),
        NodeKind::While { cond, body } => run_while(ctx, env, *cond, body),
        NodeKind::For { var, iter, body } => run_for(ctx, env, var, *iter, body),
        _ => Err(EvalError::new("nœud non exécutable en statement", node.line)),
    }
}

fn run_if(
    ctx: &Ctx,
    env: &Env,
    arms: &[NodeId],
    else_: &[NodeId],
) -> Result<Flow, EvalError> {
    for &arm in arms {
        if let NodeKind::Arm { cond, body } = ctx.g.kind(arm) {
            if eval_expr(ctx, env, *cond)?.truthy() {
                return run_block(ctx, &env.child(), body);
            }
        }
    }
    if !else_.is_empty() {
        return run_block(ctx, &env.child(), else_);
    }
    Ok(Flow::Normal)
}

fn run_while(
    ctx: &Ctx,
    env: &Env,
    cond: NodeId,
    body: &[NodeId],
) -> Result<Flow, EvalError> {
    while eval_expr(ctx, env, cond)?.truthy() {
        if let Flow::Return(v) = run_block(ctx, &env.child(), body)? {
            return Ok(Flow::Return(v));
        }
    }
    Ok(Flow::Normal)
}

fn run_for(
    ctx: &Ctx,
    env: &Env,
    var: &str,
    iter: NodeId,
    body: &[NodeId],
) -> Result<Flow, EvalError> {
    let v = eval_expr(ctx, env, iter)?;
    let items = match v {
        // Snapshot : on itère sur une copie → `push` dans le corps est sûr
        Value::List(l) => l.lock().unwrap().clone(),
        Value::Str(s) => s.chars().map(|c| Value::Str(c.to_string())).collect(),
        other => {
            return Err(EvalError::new(
                format!("for sur non-itérable ({})", other.type_name()),
                ctx.g.get(iter).line,
            ))
        }
    };
    for item in items {
        let scope = env.child();
        scope.set(var, item);
        if let Flow::Return(v) = run_block(ctx, &scope, body)? {
            return Ok(Flow::Return(v));
        }
    }
    Ok(Flow::Normal)
}

/// `l[i] = v` — mutation d'un élément indexé (négatifs OK).
fn run_index_assign(
    ctx: &Ctx,
    env: &Env,
    target: NodeId,
    index: NodeId,
    value: NodeId,
    line: u32,
) -> Result<Flow, EvalError> {
    let t = eval_expr(ctx, env, target)?;
    let v = eval_expr(ctx, env, value)?;
    let i = match eval_expr(ctx, env, index)? {
        Value::Int(i) => i,
        other => {
            return Err(EvalError::new(
                format!("index doit être int, pas {}", other.type_name()),
                line,
            ))
        }
    };
    match t {
        Value::List(l) => {
            let mut items = l.lock().unwrap();
            let n = items.len() as i64;
            let j = if i < 0 { i + n } else { i };
            if j < 0 || j >= n {
                return Err(EvalError::new(format!("index {i} hors limites (len {n})"), line));
            }
            items[j as usize] = v;
            Ok(Flow::Normal)
        }
        other => Err(EvalError::new(
            format!("{} non assignable par index", other.type_name()),
            line,
        )),
    }
}

/// Appelle une valeur : builtin ou fonction utilisateur.
pub(crate) fn call_fn(
    ctx: &Ctx,
    env: &Env,
    f: Value,
    args: Vec<Value>,
    line: u32,
) -> Result<Value, EvalError> {
    match f {
        Value::Builtin(name) => call_builtin(name, &args)
            .map_err(|m| EvalError::new(m, line)),
        Value::Func(i) => {
            let fd = &ctx.fns[i as usize];
            if args.len() != fd.params.len() {
                return Err(EvalError::new(
                    format!(
                        "'{}' attend {} args, reçu {}",
                        fd.name,
                        fd.params.len(),
                        args.len()
                    ),
                    line,
                ));
            }
            let scope = env.child();
            for (p, a) in fd.params.iter().zip(args) {
                scope.set(p, a);
            }
            match run_block(ctx, &scope, &fd.body)? {
                Flow::Return(v) => Ok(v),
                Flow::Normal => Ok(Value::None),
            }
        }
        other => Err(EvalError::new(
            format!("{} non appelable", other.type_name()),
            line,
        )),
    }
}
