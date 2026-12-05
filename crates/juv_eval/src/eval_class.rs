//! POO minimale : `class C:` → `Value::Class` ; `C(args)` →
//! `Value::Object` (constructeur `init`) ; `obj.m()` → méthode avec
//! `self` injecté ; `obj.x` / `obj.x = v` → champs.
//!
//! Une classe = un env (méthodes + attributs de classe). Une instance =
//! (classe, env de champs). `self` est un paramètre comme un autre —
//! convention, pas de magie.

use crate::env::Env;
use crate::error::EvalError;
use crate::eval_expr::Ctx;
use crate::eval_stmt::{call_fn, fn_index_of, register_fn_values, run_block};
use crate::rt::{ClassDef, ObjectInst};
use crate::value::Value;
use juv_gsp::NodeId;

/// `class C: <body>` — exécute le corps dans un env dédié (méthodes +
/// attributs de classe), enregistre la classe, lie son nom.
pub fn eval_class(
    ctx: &Ctx,
    env: &Env,
    name: &str,
    body: &[NodeId],
    line: u32,
) -> Result<(), EvalError> {
    // Env de classe = enfant de l'env englobant : les méthodes voient
    // le module/scope de définition (`Counter.total` dans `inc`).
    let cenv = env.child();
    register_fn_values(&cenv, &[]); // builtins visibles dans le corps
    // Pré-liage des méthodes (comme un module : resolve → Func + home)
    for &s in body {
        if let juv_gsp::NodeKind::FnDef { name: m, .. } = ctx.g.kind(s) {
            // Résolution PAR NŒUD : plusieurs classes/modules peuvent
            // définir `init` — la map nom→fn ne suffit pas.
            if let Some(i) = fn_index_of(ctx, s) {
                let v = Value::Func(i);
                cenv.set(m, v);
                ctx.rt.set_home(i, &cenv);
            }
        }
    }
    run_block(ctx, &cenv, body)?; // attributs de classe (assigns)
    let idx = ctx.rt.push_class(ClassDef {
        name: name.to_string(),
        env: cenv,
    });
    env.set(name, Value::Class(idx));
    let _ = line;
    Ok(())
}

/// `C(args)` — nouvelle instance + `init(obj, args)` si défini.
pub fn instantiate(
    ctx: &Ctx,
    env: &Env,
    class_idx: u32,
    args: Vec<Value>,
    line: u32,
) -> Result<Value, EvalError> {
    let cenv = ctx
        .rt
        .class_env(class_idx)
        .ok_or_else(|| EvalError::new("classe inconnue", line))?;
    let obj_idx = ctx.rt.push_object(ObjectInst {
        class: class_idx,
        fields: Env::root(),
    });
    let obj = Value::Object(obj_idx);
    if let Some(init) = cenv.get("init") {
        let mut all = Vec::with_capacity(args.len() + 1);
        all.push(obj.clone());
        all.extend(args);
        call_fn(ctx, env, init, all, line)?;
    } else if !args.is_empty() {
        let n = ctx.rt.class_name(class_idx).unwrap_or_default();
        return Err(EvalError::new(
            format!("'{n}' sans init n'attend pas d'arguments"),
            line,
        ));
    }
    Ok(obj)
}

/// Résout `obj.name` → champ d'abord, membre de classe ensuite.
pub fn obj_member(
    ctx: &Ctx,
    obj_idx: u32,
    name: &str,
    line: u32,
) -> Result<Value, EvalError> {
    let (class, fields) = ctx
        .rt
        .object(obj_idx)
        .ok_or_else(|| EvalError::new("objet inconnu", line))?;
    if let Some(v) = fields.get_local(name) {
        return Ok(v);
    }
    // Membre de classe = LOCAL à l'env de classe (les globales
    // englobantes ne sont PAS des membres de l'objet)
    ctx.rt
        .class_env(class)
        .and_then(|c| c.get_local(name))
        .ok_or_else(|| {
            EvalError::new(format!("objet sans membre '{name}'"), line)
        })
}

/// `obj.m(args)` → `classe.m(obj, args)`.
pub fn call_method(
    ctx: &Ctx,
    env: &Env,
    obj_idx: u32,
    name: &str,
    args: Vec<Value>,
    line: u32,
) -> Result<Value, EvalError> {
    let (class, _) = ctx
        .rt
        .object(obj_idx)
        .ok_or_else(|| EvalError::new("objet inconnu", line))?;
    let f = ctx
        .rt
        .class_env(class)
        .and_then(|c| c.get_local(name))
        .ok_or_else(|| {
            EvalError::new(format!("méthode '{name}' inconnue"), line)
        })?;
    let mut all = Vec::with_capacity(args.len() + 1);
    all.push(Value::Object(obj_idx));
    all.extend(args);
    call_fn(ctx, env, f, all, line)
}

/// `obj.x = v` — écrit dans les champs de l'instance.
pub fn set_field(
    ctx: &Ctx,
    obj_idx: u32,
    name: &str,
    v: Value,
    line: u32,
) -> Result<(), EvalError> {
    let (_, fields) = ctx
        .rt
        .object(obj_idx)
        .ok_or_else(|| EvalError::new("objet inconnu", line))?;
    fields.set(name, v);
    Ok(())
}
