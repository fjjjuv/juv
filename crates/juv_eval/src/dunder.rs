//! Protocoles « dunder » Python-family → méthodes juv natives :
//! `len(o)`→`o.len()` ; `x in o`→`o.contains(x)` ;
//! `o[k]`→`o.getitem(k)` ; `o[k]=v`→`o.setitem(k,v)` ;
//! `del o[k]`→`o.delitem(k)` ; `for x in o`→`o.iter()` (doit
//! rendre un itérable) ; `o()`→`o.call(…)` ; `a + o`→`o.add(a)` ou
//! réfléchi `o.radd(x)` ; `-o`→`o.neg()` ; `int/float/abs/list/set`
//! → dunders `int`/`float`/`abs`/`iter`. (`str`/`print` passent
//! déjà par `display_value` → dunder `str`.)

use crate::binop::apply_binop;
use crate::env::Env;
use crate::error::EvalError;
use crate::eval_expr::Ctx;
use crate::eval_stmt::{call_fn, iter_items};
use crate::value::Value;
use juv_syntax::BinOp;

/// `o.m(args)` — `Some(r)` si la classe définit `m`, `None` sinon
/// (l'appelant retombe sur le comportement par défaut).
pub(crate) fn call(
    ctx: &Ctx,
    env: &Env,
    o: &Value,
    m: &str,
    mut args: Vec<Value>,
    line: u32,
) -> Result<Option<Value>, EvalError> {
    let Value::Object(i) = o else { return Ok(None) };
    let class = ctx
        .rt
        .object(*i)
        .map(|(c, _)| c)
        .ok_or_else(|| EvalError::new(juv_rt::terr!("unknown object", "objet inconnu"), line))?;
    let Some(f) = crate::eval_class::class_member(ctx, class, m) else {
        return Ok(None);
    };
    let mut av = Vec::with_capacity(args.len() + 1);
    av.push(o.clone());
    av.append(&mut args);
    call_fn(ctx, env, f, av, line).map(Some)
}

fn tb(v: Value) -> Value {
    Value::Bool(v.truthy())
}

/// `l op r` — `l.<fwd>(r)` puis `r.<rev>(l)` (op réfléchi ; les
/// comparaisons échangent l'ordre : `a < b` → `b.gt(a)`).
/// `x in o` → `o.contains(x)` ; `a != b` → `ne`, sinon `not eq`
/// (repli Python). `None` → l'appelant applique `apply_binop`.
pub(crate) fn binop(
    ctx: &Ctx,
    env: &Env,
    op: BinOp,
    l: &Value,
    r: &Value,
    line: u32,
) -> Result<Option<Value>, EvalError> {
    use BinOp::*;
    if let In | NotIn = op {
        return Ok(match call(ctx, env, r, "contains", vec![l.clone()], line)? {
            Some(v) => Some(Value::Bool(v.truthy() == matches!(op, In))),
            None => None,
        });
    }
    let (fwd, rev) = match op {
        Add => ("add", "radd"),
        Sub => ("sub", "rsub"),
        Mul => ("mul", "rmul"),
        Div => ("div", "rdiv"),
        Mod => ("mod", "rmod"),
        Pow => ("pow", "rpow"),
        FloorDiv => ("floordiv", "rfloordiv"),
        Eq => ("eq", "eq"),
        Ne => ("ne", "ne"),
        Lt => ("lt", "gt"),
        Le => ("le", "ge"),
        Gt => ("gt", "lt"),
        Ge => ("ge", "le"),
        _ => return Ok(None),
    };
    let cmp = matches!(op, Eq | Ne | Lt | Le | Gt | Ge);
    for (o, m, a) in [(l, fwd, r), (r, rev, l)] {
        if let Some(v) = call(ctx, env, o, m, vec![a.clone()], line)? {
            return Ok(Some(if cmp { tb(v) } else { v }));
        }
    }
    // `!=` sans `ne` → `not eq` (repli sémantique Python).
    if let Ne = op {
        for (o, a) in [(l, r), (r, l)] {
            if let Some(v) = call(ctx, env, o, "eq", vec![a.clone()], line)? {
                return Ok(Some(Value::Bool(!v.truthy())));
            }
        }
    }
    Ok(None)
}

/// `l op r` — dunder si possible, sinon `apply_binop`.
pub(crate) fn binop_or(
    ctx: &Ctx,
    env: &Env,
    op: BinOp,
    l: Value,
    r: Value,
    line: u32,
) -> Result<Value, EvalError> {
    match binop(ctx, env, op, &l, &r, line)? {
        Some(v) => Ok(v),
        None => apply_binop(op, l, r, line),
    }
}

/// `o[k]` / `o[k]=v` / `del o[k]` → `getitem`/`setitem`/`delitem`.
pub(crate) fn getitem(ctx: &Ctx, env: &Env, o: &Value, k: Value, line: u32) -> Result<Option<Value>, EvalError> {
    call(ctx, env, o, "getitem", vec![k], line)
}

pub(crate) fn setitem(ctx: &Ctx, env: &Env, o: &Value, k: Value, v: Value, line: u32) -> Result<Option<Value>, EvalError> {
    call(ctx, env, o, "setitem", vec![k, v], line)
}

pub(crate) fn delitem(ctx: &Ctx, env: &Env, o: &Value, k: Value, line: u32) -> Result<Option<Value>, EvalError> {
    call(ctx, env, o, "delitem", vec![k], line)
}

/// `for x in v` / splat / HOF — `iter` dunder → itérable, sinon
/// `iter_items` direct. Le rendu de `iter` est matérialisé.
pub(crate) fn iterate(
    ctx: &Ctx,
    env: &Env,
    v: &Value,
    line: u32,
    pairs: bool,
) -> Result<Vec<Value>, EvalError> {
    match call(ctx, env, v, "iter", Vec::new(), line)? {
        Some(r) => iter_items(&r, line, pairs),
        None => iter_items(v, line, pairs),
    }
}
