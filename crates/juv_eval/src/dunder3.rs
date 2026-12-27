//! `super()` — pile thread-local « classe définissante » (une
//! entrée par frame d'appel : méthode = `Some(class_idx)`, fn
//! ordinaire = `None` — le pendant du `__class__` cell Python)
//! + l'objet-VUE qui dispatch depuis la base du curseur.

use std::cell::RefCell;

use crate::env::Env;
use crate::error::EvalError;
use crate::vm::err;
use crate::eval_expr::Ctx;
use crate::rt::ObjectInst;
use crate::value::Value;

thread_local! {
    static SUPER: RefCell<Vec<Option<u32>>> = RefCell::new(Vec::new());
}

pub(crate) fn push_super(c: Option<u32>) {
    SUPER.with(|s| s.borrow_mut().push(c));
}

pub(crate) fn pop_super() {
    SUPER.with(|s| {
        s.borrow_mut().pop();
    });
}

/// TCall/TCO : la frame est réutilisée — le sommet devient la cible.
pub(crate) fn swap_super(c: Option<u32>) {
    SUPER.with(|s| {
        if let Some(t) = s.borrow_mut().last_mut() {
            *t = c;
        }
    });
}

pub(crate) fn mark_super() -> usize {
    SUPER.with(|s| s.borrow().len())
}

/// Repli après erreur : revient à la profondeur d'entrée.
pub(crate) fn trunc_super(n: usize) {
    SUPER.with(|s| s.borrow_mut().truncate(n));
}

/// RAII — pousse `c` à l'entrée d'un appel, dépile en sortie
/// (erreurs comprises : `Drop` passe toujours).
pub(crate) struct SuperGuard;
impl SuperGuard {
    pub(crate) fn enter(c: Option<u32>) -> Self {
        push_super(c);
        SuperGuard
    }
}
impl Drop for SuperGuard {
    fn drop(&mut self) {
        pop_super();
    }
}

/// `super()` / `super(C)` / `super(o)` / `super(C, o)`.
/// `slf` = slot `self` passé par la VM (interpréteur : `env`).
pub(crate) fn sup(
    ctx: &Ctx,
    env: &Env,
    args: &[Value],
    line: u32,
    slf: Option<Value>,
) -> Result<Option<Value>, EvalError> {
    match args {
        [] => {
            // Curseur = classe définissante de la méthode COURANTE
            // (sommet de pile), pas `type(self)` — sinon
            // `super().init()` boucle en héritage multi-niveaux.
            let Some(c) = SUPER.with(|s| s.borrow().last().copied()).flatten()
            else {
                return Err(err(
                    juv_rt::terr!("super(): not in a method", "super() : hors d'une méthode"),
                    line,
                ));
            };
            let Some(Value::Object(i)) = env.get("self").or(slf) else {
                return Err(err(
                    juv_rt::terr!("super(): no self in scope", "super() : pas de self en scope"),
                    line,
                ));
            };
            Ok(Some(view(ctx, i, c, line)?))
        }
        [Value::Class(c)] => Ok(Some(Value::Class(base(ctx, *c, line)?))),
        [Value::Class(c), Value::Object(i)] => {
            Ok(Some(view(ctx, *i, *c, line)?))
        }
        [Value::Object(i)] => {
            let (c, _) = obj(ctx, *i, line)?;
            Ok(Some(view(ctx, *i, c, line)?))
        }
        _ => Err(err(
            juv_rt::terr!("super() takes 0-2 args", "super() prend 0-2 args"),
            line,
        )),
    }
}

/// `type(obj)` → chaîne de bases jusqu'à `cursor`, puis vue
/// dispatchant depuis `base(cursor)` — champs PARTAGÉS (mutations
/// visibles sur l'objet réel).
fn view(
    ctx: &Ctx,
    i: u32,
    cursor: u32,
    line: u32,
) -> Result<Value, EvalError> {
    let (mut c, fields) = obj(ctx, i, line)?;
    while c != cursor {
        c = ctx.rt.class_base(c).ok_or_else(|| {
            err(
                juv_rt::terr!(
                    "super(): class not in type(self)'s bases",
                    "super() : classe absente des bases de type(self)"
                ),
                line,
            )
        })?;
    }
    let target = base(ctx, c, line)?;
    Ok(Value::Object(ctx.rt.push_object(ObjectInst {
        class: target,
        fields,
    })))
}

fn obj(ctx: &Ctx, i: u32, line: u32) -> Result<(u32, Env), EvalError> {
    ctx.rt
        .object(i)
        .ok_or_else(|| err(juv_rt::terr!("unknown object", "objet inconnu"), line))
}

fn base(ctx: &Ctx, c: u32, line: u32) -> Result<u32, EvalError> {
    ctx.rt.class_base(c).ok_or_else(|| {
        err(
            juv_rt::terr!("super(): class has no base", "super() : classe sans base"),
            line,
        )
    })
}
