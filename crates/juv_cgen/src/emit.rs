//! C emission of a Juv fn — numeric subset (v1):
//! int/float/bool params, typed local vars, Int/Float/Bool return
//! (Float en bit-patterns — ABI int64_t universelle).
//!
//! stmts: return, local assign, expr-stmt, if/elif/else, while (no
//! else), for `x in range(..)` (no else), break/continue/pass, seq.
//! Everything else → `None`: the fn stays interpreted (C9 deopt).

use crate::c_name;
use crate::emit_stmt::{stmts, Ctx};
use crate::ty::Ty;
use juv_gsp::{Graph, NodeId, NodeKind};
use std::collections::BTreeMap;

/// Do all `body` paths end with `return`?
/// (`if` without `else` → no: the empty branch falls to `none`.)
fn ends_return(g: &Graph, body: &[NodeId]) -> bool {
    use NodeKind::*;
    match body.last() {
        Some(&s) => match g.kind(s) {
Return(_) | ExprStmt(_) => true, // ExprStmt = implicit return
            If { arms, else_ } => {
                !else_.is_empty()
                    && ends_return(g, else_)
                    && arms.iter().all(|a| match g.kind(*a) {
                        Arm { body, .. } => ends_return(g, body),
                        _ => false,
                    })
            }
            Seq { body } => ends_return(g, body),
            _ => false,
        },
        None => false,
    }
}

/// Signature of the module's compilable fns: name → (params, ret).
/// The return is a fixpoint estimate (recomputed each
/// pass — cross calls consume it).
pub type Sigs = BTreeMap<String, (Vec<Ty>, Ty)>;

/// Emits `int64_t juv_<name>(args…)` → `Some((src, ret))`; `None` =
/// out of scope. `ptys` = param types (crystal signature).
pub fn emit_fn(
    g: &Graph,
    name: &str,
    params: &[String],
    ptys: &[Ty],
    body: &[NodeId],
    sigs: &Sigs,
) -> Option<(String, Ty)> {
    if params.len() != ptys.len() {
        return None;
    }
    // All paths must end with `return`: a fallthrough
    // rendrait `none` en Juv mais 0 en C → refus (bug historique).
    // Also accepted: `if…elif…else` where EVERY branch returns
    // (`def f: if c: return 1 else: return 2` — couverture ++).
    if !ends_return(g, body) {
        return None;
    }
    let mut vars = BTreeMap::new();
    for (p, t) in params.iter().zip(ptys) {
        vars.insert(p.clone(), *t);
    }
    let mut ctx = Ctx {
        g,
        vars,
        sigs,
        ret: None,
        ens: Vec::new(),
        reads: std::cell::RefCell::new(std::collections::BTreeSet::new()),
        builders: std::collections::BTreeSet::new(),
    };
    // Pre-pass: each variable's type (order of appearance;
    // reassignment of another type → refusal).
    for s in body {
        crate::emit_vars::collect_vars(&mut ctx, *s)?;
    }
    ctx.builders = crate::emit_build::builder_vars(g, body, &ctx.vars);
    // C signature: every parameter = int64_t slot; float → `_p`
    // then `double p` in the prologue. Arity >8 → `f(int64_t* a)`.
    let arr = params.len() > 8;
    let mut w = if arr {
        format!("int64_t {}(int64_t* a) {{\n", c_name(name))
    } else {
        let args: Vec<String> = params
            .iter()
            .zip(ptys)
            .map(|(p, t)| match t {
                Ty::Float => format!("int64_t _{p}"),
                _ if ctx.builders.contains(p) => format!("int64_t _{p}"),
                _ => format!("int64_t {p}"),
            })
            .collect();
        format!("int64_t {}({}) {{\n", c_name(name), args.join(", "))
    };
    for (i, (p, t)) in params.iter().zip(ptys).enumerate() {
        match (t, arr, ctx.builders.contains(p)) {
            (_, true, true) => {
                w += &format!("  int64_t {p} = juv_srst(0, a[{i}]);\n");
            }
            (_, false, true) => {
                w += &format!("  int64_t {p} = juv_srst(0, _{p});\n");
            }
            (Ty::Float, true, _) => {
                w += &format!("  double {p} = juv_i2d(a[{i}]);\n");
            }
            (Ty::Float, false, _) => {
                w += &format!("  double {p} = juv_i2d(_{p});\n");
            }
            (_, true, _) => w += &format!("  int64_t {p} = a[{i}];\n"),
            _ => {}
        }
    }
    // Hoisted (typed) locals — Juv scope = whole fn. Builders
    // à 0 : `juv_srst`/`juv_sapp` lisent l'en-tête du buffer.
    let locals: Vec<(&String, Ty)> = ctx
        .vars
        .iter()
        .filter(|(n, _)| !params.contains(n))
        .map(|(n, t)| (n, *t))
        .collect();
    if !locals.is_empty() {
        for (l, t) in locals {
            let ct = if t == Ty::Float { "double" } else { "int64_t" };
            let z = if ctx.builders.contains(l) { " = 0" } else { "" };
            w += &format!("  {ct} {l}{z};\n");
        }
    }
    let (last, head) = body.split_last().unwrap();
    for s in head {
        stmts(&mut ctx, *s, &mut w, 1)?;
    }
    crate::emit_tail::stmts_tail(&mut ctx, *last, &mut w, 1)?;
    w += "}\n";
    // Self-recursion → depth-counter wrapper (emit_rec).
    w = crate::emit_rec::wrap_if_rec(g, name, params, ptys, body, arr, w);
    Some((w, ctx.ret?))
}
