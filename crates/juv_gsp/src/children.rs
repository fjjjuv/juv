//! Structural remapping of a node's children — building block of
//! rewriting (`rewrite.rs`): `map_children` applies `f` to each
//! child NodeId and rebuilds the NodeKind.

use crate::node::{NodeId, NodeKind};

/// Replaces each child NodeId with `f(child)`.
pub fn map_children(kind: &NodeKind, f: &mut impl FnMut(NodeId) -> NodeId) -> NodeKind {
    use NodeKind::*;
    // Local macros: each closure only lives for one map —
    // borrows of `f` are sequential (not simultaneous).
    macro_rules! mv {
        ($xs:expr) => {
            $xs.iter().map(|&x| f(x)).collect()
        };
    }
    macro_rules! ov {
        ($x:expr) => {
            $x.map(|x| f(x))
        };
    }
    match kind {
        // leaves
        Int(_) | Float(_) | Str(_) | Bool(_) | NoneLit | Ident(_)
        | Break | Continue | Pass | Import { .. } | FromImport { .. }
        | Foreign { .. } | ForeignStruct { .. } => kind.clone(),
        Call { func, args } => Call { func: f(*func), args: mv!(args) },
        Binary { op, lhs, rhs } => Binary { op: *op, lhs: f(*lhs), rhs: f(*rhs) },
        Unary { op, operand } => Unary { op: *op, operand: f(*operand) },
        Propagate(e) => Propagate(f(*e)),
        Yield(e) => Yield(f(*e)),
        Spread(e) => Spread(f(*e)),
        Kwarg { name, value } => Kwarg { name: name.clone(), value: f(*value) },
        KwSpread(e) => KwSpread(f(*e)),
        List(xs) => List(mv!(xs)),
        Index { obj, index } => Index { obj: f(*obj), index: f(*index) },
        Slice { obj, lo, hi, step } => {
            Slice { obj: f(*obj), lo: ov!(lo), hi: ov!(hi), step: ov!(step) }
        }
        FStr(xs) => FStr(mv!(xs)),
        Dict(ps) => Dict(ps.iter().map(|(k, x)| (f(*k), f(*x))).collect()),
        Set(xs) => Set(mv!(xs)),
        SComp { expr, vars, iter, cond } => SComp {
            expr: f(*expr),
            vars: vars.clone(),
            iter: f(*iter),
            cond: ov!(cond),
        },
        LComp { expr, vars, iter, cond } => LComp {
            expr: f(*expr),
            vars: vars.clone(),
            iter: f(*iter),
            cond: ov!(cond),
        },
        DComp { k, v: val, vars, iter, cond } => DComp {
            k: f(*k),
            v: f(*val),
            vars: vars.clone(),
            iter: f(*iter),
            cond: ov!(cond),
        },
        Ternary { cond, then, else_ } => {
            Ternary { cond: f(*cond), then: f(*then), else_: f(*else_) }
        }
        CmpChain { first, ops } => CmpChain {
            first: f(*first),
            ops: ops.iter().map(|(op, x)| (*op, f(*x))).collect(),
        },
        Lambda { params, body } => Lambda { params: params.clone(), body: f(*body) },
        Attr { obj, name } => Attr { obj: f(*obj), name: name.clone() },
        MethodCall { obj, name, args } => {
            MethodCall { obj: f(*obj), name: name.clone(), args: mv!(args) }
        }
        FnDef { name, params, defaults, star, kw, decorators, body } => FnDef {
            name: name.clone(),
            params: params.clone(),
            defaults: defaults.iter().map(|d| ov!(d)).collect(),
            star: star.clone(),
            kw: kw.clone(),
            decorators: mv!(decorators),
            body: mv!(body),
        },
        Global(names) => Global(names.clone()),
        Nonlocal(names) => Nonlocal(names.clone()),
        With { expr, name, body } => With {
            expr: f(*expr),
            name: name.clone(),
            body: mv!(body),
        },
        Return(e) => Return(f(*e)),
        Assign { name, mutable, value } => {
            Assign { name: name.clone(), mutable: *mutable, value: f(*value) }
        }
        IndexAssign { target, index, value } => {
            IndexAssign { target: f(*target), index: f(*index), value: f(*value) }
        }
        If { arms, else_ } => If { arms: mv!(arms), else_: mv!(else_) },
        Arm { cond, body } => Arm { cond: f(*cond), body: mv!(body) },
        Match { subject, arms } => Match { subject: f(*subject), arms: mv!(arms) },
        MatchArm { pat, guard, body } => MatchArm {
            pat: f(*pat),
            guard: ov!(guard),
            body: mv!(body),
        },
        While { cond, body, else_ } => {
            While { cond: f(*cond), body: mv!(body), else_: mv!(else_) }
        }
        For { vars, iter, body, else_ } => {
            For { vars: vars.clone(), iter: f(*iter), body: mv!(body), else_: mv!(else_) }
        }
        Unpack { names, value } => Unpack { names: names.clone(), value: f(*value) },
        MultiAssign { names, mutable, value } => {
            MultiAssign { names: names.clone(), mutable: *mutable, value: f(*value) }
        }
        Seq { body } => Seq { body: mv!(body) },
        ExprStmt(e) => ExprStmt(f(*e)),
        Assert { cond, msg } => Assert { cond: f(*cond), msg: ov!(msg) },
        Try { body, excepts, finally_ } => Try {
            body: mv!(body),
            excepts: mv!(excepts),
            finally_: mv!(finally_),
        },
        Xcp { ty, name, body } => Xcp {
            ty: ov!(ty),
            name: name.clone(),
            body: mv!(body),
        },
        Raise(e) => Raise(f(*e)),
        Class { name, base, decorators, body } => Class {
            name: name.clone(),
            base: ov!(base),
            decorators: mv!(decorators),
            body: mv!(body),
        },
        AttrAssign { obj, name, value } => {
            AttrAssign { obj: f(*obj), name: name.clone(), value: f(*value) }
        }
        Module(xs) => Module(mv!(xs)),
        Requires(xs) => Requires(mv!(xs)),
        Ensures(xs) => Ensures(mv!(xs)),
        State(xs) => State(mv!(xs)),
        Del { targets } => Del { targets: mv!(targets) },
    }
}
