//! Expression evaluation — this is where causality lives (I-5).
//!
//! `Binary { lhs, rhs }`: lhs and rhs are **causally independent**
//! → if the budget allows, rhs goes to another thread while
//! the current one evaluates lhs. Zero annotations, derived parallelism.

use super::*;
use super::call::eval_call;
use super::index::eval_index;
use super::method::{attr_val, eval_method_call};
use super::ops::{eval_binary, eval_cmp_chain};

pub(crate) fn eval_inner(ctx: &Ctx, env: &Env, id: NodeId) -> Result<Value, EvalError> {
    let node = ctx.g.get(id);
    match &node.kind {
        NodeKind::Int(v) => Ok(Value::Int(*v)),
        NodeKind::Float(b) => Ok(Value::Float(f64::from_bits(*b))),
        NodeKind::Str(s) => Ok(Value::Str(s.clone())),
        NodeKind::Bool(b) => Ok(Value::Bool(*b)),
        NodeKind::NoneLit => Ok(Value::None),
        NodeKind::Ident(name) => env
            .get(name) // locals + parent chain (params first!)
            .or_else(|| ctx.resolve.get(name).cloned()) // builtins/fns pré-liées
            .ok_or_else(|| {
                // D1 — position + "did you mean" over the full
                // visible namespace (scope vars + fns + builtins).
                crate::suggest::hint(
                    EvalError::at(
                        juv_rt::terr!("unknown name '{name}'", "nom inconnu '{name}'"),
                        node.span,
                    ),
                    name,
                    crate::suggest::candidates(ctx, env),
                )
            }),
        NodeKind::List(items) => {
            let mut out = Vec::with_capacity(items.len());
            for i in items {
                // `[a, *xs, b]` — un Spread splice ses éléments
                // (and captures the middle slice as a pattern).
                if let NodeKind::Spread(e) = ctx.g.kind(*i) {
                    match eval_expr(ctx, env, *e)? {
                        Value::List(l) => out.extend(l.lock().unwrap().iter().cloned()),
                        Value::Set(s) => out.extend(s.lock().unwrap().iter().map(|k| k.to_value())),
                        v => {
                            return Err(EvalError::new(
                                juv_rt::terr!("* splat expects a list/set, got {}", "* éclaté attend une liste/set, trouvé {}", v.type_name()),
                                node.line,
                            ))
                        }
                    }
                } else {
                    out.push(eval_expr(ctx, env, *i)?);
                }
            }
            Ok(Value::list(out))
        }
        NodeKind::Dict(pairs) => {
            let mut m = std::collections::BTreeMap::new();
            for (k, v) in pairs {
                let key = eval_expr(ctx, env, *k)?;
                let rk = juv_rt::RtKey::of(&key).map_err(|e| err(&e, node.line))?;
                m.insert(rk, eval_expr(ctx, env, *v)?);
            }
            Ok(Value::dict(m))
        }
        NodeKind::Set(items) => {
            let mut s = std::collections::BTreeSet::new();
            for i in items {
                let v = eval_expr(ctx, env, *i)?;
                s.insert(juv_rt::RtKey::of(&v).map_err(|e| err(&e, node.line))?);
            }
            Ok(Value::set(s))
        }
        NodeKind::Index { obj, index } => eval_index(ctx, env, *obj, *index, node.line),
        NodeKind::Slice { obj, lo, hi, step } => crate::eval_slice::eval_slice(
            ctx, env, *obj, *lo, *hi, *step, node.line,
        ),
        NodeKind::FStr(parts) => {
            let mut s = String::new();
            for p in parts {
                match ctx.g.kind(*p) {
                    NodeKind::Str(lit) => s.push_str(lit),
                    _ => {
                        let v = eval_expr(ctx, env, *p)?;
                        s.push_str(&crate::eval_stmt::display_value(
                            ctx, env, &v, node.line,
                        )?)
                    }
                }
            }
            Ok(Value::Str(s))
        }
        NodeKind::Unary { op, operand } => {
            let v = eval_expr(ctx, env, *operand)?;
            match UnOp::try_from(*op).map_err(|_| err("op unaire ?", node.line))? {
                UnOp::Neg => crate::dunder2::neg_or(ctx, env, v, node.line),
                UnOp::Not => Ok(Value::Bool(!v.truthy())),
            }
        }
        NodeKind::Binary { op, lhs, rhs } => eval_binary(ctx, env, *op, *lhs, *rhs, node.line),
        NodeKind::Call { func, args } => eval_call(ctx, env, *func, args, node.line),
        NodeKind::Ternary { cond, then, else_ } => {
            if eval_expr(ctx, env, *cond)?.truthy() {
                eval_expr(ctx, env, *then)
            } else {
                eval_expr(ctx, env, *else_)
            }
        }
        NodeKind::CmpChain { first, ops } => eval_cmp_chain(ctx, env, *first, ops, node.line),
        NodeKind::LComp { expr, vars, iter, cond } => crate::eval_comp::eval_lcomp(
            ctx, env, *expr, vars, *iter, *cond, node.line,
        ),
        NodeKind::DComp { k, v, vars, iter, cond } => crate::eval_comp::eval_dcomp(
            ctx, env, *k, *v, vars, *iter, *cond, node.line,
        ),
        NodeKind::SComp { expr, vars, iter, cond } => crate::eval_comp::eval_scomp(
            ctx, env, *expr, vars, *iter, *cond, node.line,
        ),
        // `e?` — none → propagation sentinel (early none
        // return of the enclosing function), else value of e
        NodeKind::Propagate(e) => {
            match eval_expr(ctx, env, *e)? {
                Value::None => Err(EvalError::propagate_none(node.line)),
                v => Ok(v),
            }
        }
        NodeKind::Attr { obj, name } => {
            let o = eval_expr(ctx, env, *obj)?;
            attr_val(ctx, o, name, node.line)
        }
        NodeKind::MethodCall { obj, name, args } => {
            eval_method_call(ctx, env, *obj, name, args, node.line)
        }
        // `lambda p: e` → closure : capture l'env COURANT (portée
        // lexical), indexed in the registry.
        NodeKind::Lambda { params, body } => {
            let i = ctx.rt.closure_register(crate::closures::ClosureDef {
                params: params.clone(),
                body: crate::closures::ClosureBody::Lambda(*body),
                env: env.clone(),
            });
            Ok(Value::Closure(i))
        }
        _ => Err(err(&juv_rt::terr!("node not evaluable as expression", "nœud non évaluable en expression"), node.line)),
    }
}
