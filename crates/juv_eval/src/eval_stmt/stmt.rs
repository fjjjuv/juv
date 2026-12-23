//! Statement dispatch — `run_stmt` (position patch) + the NodeKind match.

use super::*;
use super::fndef::run_fndef;

/// Statement dispatch wrapper — patches the error's position
/// with the statement's span (interned without dedup = exact).
/// Wraps `run_stmt_inner` so `return Err` exits are patched too.
pub(crate) fn run_stmt(ctx: &Ctx, env: &Env, id: NodeId) -> Result<Flow, EvalError> {
    let node = ctx.g.get(id);
    let r = run_stmt_inner(ctx, env, id);
    r.map_err(|mut e| {
        crate::error::patch_loc(&mut e, node.span);
        e
    })
}

fn run_stmt_inner(ctx: &Ctx, env: &Env, id: NodeId) -> Result<Flow, EvalError> {
    let node = ctx.g.get(id);
    match &node.kind {
        // Scope: `def` binds its function in the CURRENT env —
        // nested/class defs become local (top-level ones are
        // also pre-bound globally for hoisting).
        NodeKind::FnDef { name, decorators, .. } => {
            run_fndef(ctx, env, id, name, decorators, node.line)
        }
        NodeKind::Return(e) => {
            // TCO (C6): `return f(args)` to the current fn →
            // TailCall → trampoline in call_func, no pushing.
            if let NodeKind::Call { func, args } = ctx.g.kind(*e) {
                if let Some(tc) = try_tailcall(ctx, env, *func, args)? {
                    return Ok(tc);
                }
            }
            Ok(Flow::Return(eval_expr(ctx, env, *e)?))
        }
        NodeKind::Assign { name, value, .. } => {
            let v = eval_expr(ctx, env, *value)?;
            env.assign(name, v);
            Ok(Flow::Normal(Value::None))
        }
        NodeKind::ExprStmt(e) => Ok(Flow::Normal(eval_expr(ctx, env, *e)?)),
        NodeKind::IndexAssign { target, index, value } => {
            let t = eval_expr(ctx, env, *target)?;
            let v = eval_expr(ctx, env, *value)?;
            let idx = eval_expr(ctx, env, *index)?;
            index_set(t, idx, v, node.line).map(Flow::Normal)
        }
        NodeKind::Seq { body } => run_block(ctx, env, body),
        NodeKind::Match { subject, arms } => run_match(ctx, env, *subject, arms, node.line),
        NodeKind::If { arms, else_ } => run_if(ctx, env, arms, else_),
        NodeKind::Break => Ok(Flow::Break),
        NodeKind::Continue => Ok(Flow::Continue),
        NodeKind::Pass => Ok(Flow::Normal(Value::None)),
        NodeKind::Raise(e) => {
            let v = eval_expr(ctx, env, *e)?;
            let mut err = EvalError::raised(v.clone(), node.line);
            // nicer message for objects (`<A>` vs `<object>`)
            if matches!(v, Value::Object(_)) {
                err.msg = display_value(ctx, env, &v, node.line)
                    .unwrap_or_else(|_| format!("{v}"));
            }
            Err(err)
        }
        // `yield e` — produces a value to the enclosing generator
        NodeKind::Yield(e) => {
            let v = eval_expr(ctx, env, *e)?;
            ctx.rt.push_yield(v);
            Ok(Flow::Normal(Value::None))
        }
        NodeKind::Try { body, excepts, finally_ } => {
            run_try(ctx, env, body, excepts, finally_, node.line)
        }
        // M6 — ces blocs n'ont de sens qu'en TÊTE d'un def :
        // call_func extracts them before running the normal body.
        NodeKind::Requires(_) | NodeKind::Ensures(_) | NodeKind::State(_) => Err(EvalError::new(
            juv_rt::terr!("requires/ensures/state: only at the head of a def", "requires/ensures/state : en tête d'un def uniquement"),
            node.line,
        )),
        NodeKind::Global(names) => {
            names.iter().for_each(|n| env.declare_global(n));
            Ok(Flow::Normal(Value::None))
        }
        NodeKind::With { expr, name, body } => {
            run_with(ctx, env, *expr, name, body, node.line)
        }
        NodeKind::Import { path, alias } => {
            crate::imports::eval_import(ctx, env, path, alias, node.line)?;
            Ok(Flow::Normal(Value::None))
        }
        NodeKind::FromImport { path, names } => {
            crate::imports::eval_from_import(ctx, env, path, names, node.line)?;
            Ok(Flow::Normal(Value::None))
        }
        NodeKind::Foreign { lib, name, params, ret } => {
            crate::foreign::run_foreign(env, lib, name, params, ret, node.line)?;
            Ok(Flow::Normal(Value::None))
        }
        NodeKind::ForeignStruct { lib, name, fields } => {
            crate::foreign::run_foreign_struct(
                env, lib, name, fields, node.line,
            )?;
            Ok(Flow::Normal(Value::None))
        }
        NodeKind::Class { name, base, decorators, body } => {
            crate::eval_class::eval_class(ctx, env, name, base, body, node.line)?;
            if !decorators.is_empty() {
                let v = env.get(name).unwrap_or(Value::None);
                let d = apply_decorators(ctx, env, v, decorators, node.line)?;
                env.set(name, d);
            }
            Ok(Flow::Normal(Value::None))
        }
        NodeKind::AttrAssign { obj, name, value } => {
            let o = eval_expr(ctx, env, *obj)?;
            let v = eval_expr(ctx, env, *value)?;
            attr_set(ctx, o, name, v, node.line).map(Flow::Normal)
        }
        NodeKind::While { cond, body, else_ } => {
            run_while(ctx, env, *cond, body, else_)
        }
        NodeKind::For { vars, iter, body, else_ } => {
            run_for(ctx, env, vars, *iter, body, else_)
        }
        NodeKind::Unpack { names, value } => {
            run_unpack(ctx, env, names, *value, node.line)
        }
        // `a = b = v` — value evaluated ONCE, bound to all names
        NodeKind::MultiAssign { names, value, .. } => {
            let v = eval_expr(ctx, env, *value)?;
            names.iter().for_each(|n| env.assign(n, v.clone()));
            Ok(Flow::Normal(Value::None))
        }
        NodeKind::Assert { cond, msg } => {
            if !eval_expr(ctx, env, *cond)?.truthy() {
                let detail = match msg {
                    Some(m) => format!(" : {}", eval_expr(ctx, env, *m)?),
                    None => String::new(),
                };
                return Err(EvalError::new(
                    format!("assertion échouée{detail}"),
                    node.line,
                ));
            }
            Ok(Flow::Normal(Value::None))
        }
        _ => Err(EvalError::new(juv_rt::terr!("node not executable as statement", "nœud non exécutable en statement"), node.line)),
    }
}

