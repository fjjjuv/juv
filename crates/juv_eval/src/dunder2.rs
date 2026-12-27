//! Dunders — builtins routés, `o()` (`call`), `-o` (`neg`),
//! bras `Bin`/`SBin*` de la VM.

use crate::dunder::{binop_or, call};
use crate::env::Env;
use crate::error::EvalError;
use crate::vm::err;
use crate::eval_expr::Ctx;
use crate::eval_stmt::call_fn_named;
use crate::value::Value;
use crate::vm::Fr;
use juv_syntax::BinOp;

/// `len/int/float/abs/list/set` sur Object → dunder (`list`/`set`
/// consomment le rendu de `iter` via le builtin standard).
/// `str`/`print` passent déjà par `display_value` → dunder `str`.
/// `slf` = slot `self` du frame VM (interpréteur : `None`).
pub(crate) fn builtin(
    ctx: &Ctx,
    env: &Env,
    name: &str,
    args: &[Value],
    line: u32,
    slf: Option<Value>,
) -> Result<Option<Value>, EvalError> {
    if name == "super" {
        return crate::dunder3::sup(ctx, env, args, line, slf);
    }
    if name == "staticmethod" {
        // Décorateur : marque le fn index → `o.m()` n'injecte pas
        // `self` (voir `member::call_method_named`).
        let Some(f) = args.first() else { return Ok(None) };
        let Some(i) = ctx.rt.fn_index_of_val(f) else {
            return Err(err(
                juv_rt::terr!("staticmethod expects a function", "staticmethod attend une fonction"),
                line,
            ));
        };
        ctx.rt.mark_static(i);
        return Ok(Some(f.clone()));
    }
    let m = match name {
        "len" | "int" | "float" | "abs" => name,
        "list" | "set" => "iter",
        _ => return Ok(None),
    };
    let Some(o) = args.first() else { return Ok(None) };
    let Some(v) = call(ctx, env, o, m, Vec::new(), line)? else {
        return Ok(None);
    };
    if name == "len" && !matches!(v, Value::Int(_)) {
        return Err(EvalError::new(
            juv_rt::terr!("len: method must return int, got {}", "len : la méthode doit rendre int, reçu {}", v.type_name()),
            line,
        ));
    }
    Ok(Some(match name {
        "list" | "set" => juv_rt::call_builtin(name, &[v])
            .map_err(|e| EvalError::new(e, line))?,
        _ => v,
    }))
}

/// `o(args)` — dunder `call`, sinon erreur « non appelable ».
pub(crate) fn obj_call(
    ctx: &Ctx,
    env: &Env,
    o: Value,
    mut args: Vec<Value>,
    named: Vec<(String, Value)>,
    line: u32,
) -> Result<Value, EvalError> {
    let Value::Object(i) = o else { unreachable!() };
    let class = ctx
        .rt
        .object(i)
        .map(|(c, _)| c)
        .ok_or_else(|| EvalError::new(juv_rt::terr!("unknown object", "objet inconnu"), line))?;
    if let Some(f) = crate::eval_class::class_member(ctx, class, "call") {
        let mut av = Vec::with_capacity(args.len() + 1);
        av.push(Value::Object(i));
        av.append(&mut args);
        return call_fn_named(ctx, env, f, av, named, line);
    }
    Err(EvalError::new(
        juv_rt::terr!("object not callable (no `call` method)", "objet non appelable (pas de méthode `call`)"),
        line,
    ))
}

/// `-v` — dunder `neg` sinon `neg` standard.
pub(crate) fn neg_or(
    ctx: &Ctx,
    env: &Env,
    v: Value,
    line: u32,
) -> Result<Value, EvalError> {
    match call(ctx, env, &v, "neg", Vec::new(), line)? {
        Some(r) => Ok(r),
        None => crate::eval_expr::neg(v, line),
    }
}

/// `Bin` VM — Object en opérande → dunder, sinon `nump::stk_bin`
/// (chemin int sans alloc).
pub(crate) fn stk_bin(
    ctx: &Ctx,
    env: &Env,
    op: BinOp,
    fr: &mut Fr,
    line: u32,
) -> Result<(), EvalError> {
    let n = fr.v.len();
    if !matches!(fr.v[n - 2], Value::Object(_))
        && !matches!(fr.v[n - 1], Value::Object(_))
    {
        return crate::nump::stk_bin(op, fr, line);
    }
    let (r, l) = (fr.pop(), fr.pop());
    fr.push(binop_or(ctx, env, op, l, r, line)?);
    Ok(())
}

/// `SBin*` VM — slots lus sans pop ; Object → dunder.
pub(crate) fn sbin(
    ctx: &Ctx,
    env: &Env,
    op: BinOp,
    l: Value,
    r: Value,
) -> Result<Value, EvalError> {
    binop_or(ctx, env, op, l, r, 0)
}
