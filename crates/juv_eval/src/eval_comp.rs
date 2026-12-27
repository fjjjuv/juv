//! Compréhensions : `[e for vars in it if c]` et `{k: v for vars in it}`.
//!
//! Loop variables live in a dedicated scope (they don't leak
//! — Python 3 semantics). Deterministic iteration: dicts = keys
//! triées, listes = ordre.

use crate::env::Env;
use crate::error::EvalError;
use crate::eval_expr::{eval_expr, Ctx};
use crate::eval_stmt::bind_vars;
use crate::value::Value;
use juv_gsp::NodeId;
use juv_rt::RtKey;
use std::collections::{BTreeMap, BTreeSet};

/// `[expr for vars in iter if cond]`.
pub fn eval_lcomp(
    ctx: &Ctx,
    env: &Env,
    expr: NodeId,
    vars: &[String],
    iter: NodeId,
    cond: Option<NodeId>,
    line: u32,
) -> Result<Value, EvalError> {
    let it = eval_expr(ctx, env, iter)?;
    let items = crate::dunder::iterate(ctx, env, &it, line, vars.len() > 1)?;
    let scope = env.child();
    let mut out = Vec::new();
    for item in items {
        bind_vars(&scope, vars, item, line, false)?;
        if let Some(c) = cond {
            if !eval_expr(ctx, &scope, c)?.truthy() {
                continue;
            }
        }
        out.push(eval_expr(ctx, &scope, expr)?);
    }
    Ok(Value::list(out))
}

/// `{e for vars in iter if cond}` — compréhension set (clés hachables).
pub fn eval_scomp(
    ctx: &Ctx,
    env: &Env,
    expr: NodeId,
    vars: &[String],
    iter: NodeId,
    cond: Option<NodeId>,
    line: u32,
) -> Result<Value, EvalError> {
    let it = eval_expr(ctx, env, iter)?;
    let items = crate::dunder::iterate(ctx, env, &it, line, vars.len() > 1)?;
    let scope = env.child();
    let mut s = BTreeSet::new();
    for item in items {
        bind_vars(&scope, vars, item, line, false)?;
        if let Some(c) = cond {
            if !eval_expr(ctx, &scope, c)?.truthy() {
                continue;
            }
        }
        let v = eval_expr(ctx, &scope, expr)?;
        s.insert(
            juv_rt::RtKey::of(&v).map_err(|e| EvalError::new(e, line))?,
        );
    }
    Ok(Value::set(s))
}

/// `{k: v for vars in iter if cond}` — duplicate key: last wins
/// (sémantique Python).
pub fn eval_dcomp(
    ctx: &Ctx,
    env: &Env,
    k: NodeId,
    v: NodeId,
    vars: &[String],
    iter: NodeId,
    cond: Option<NodeId>,
    line: u32,
) -> Result<Value, EvalError> {
    let it = eval_expr(ctx, env, iter)?;
    let items = crate::dunder::iterate(ctx, env, &it, line, vars.len() > 1)?;
    let scope = env.child();
    let mut m: BTreeMap<RtKey, Value> = BTreeMap::new();
    for item in items {
        bind_vars(&scope, vars, item, line, false)?;
        if let Some(c) = cond {
            if !eval_expr(ctx, &scope, c)?.truthy() {
                continue;
            }
        }
        let key = eval_expr(ctx, &scope, k)?;
        let rk = RtKey::of(&key).map_err(|e| EvalError::new(e, line))?;
        m.insert(rk, eval_expr(ctx, &scope, v)?);
    }
    Ok(Value::dict(m))
}
