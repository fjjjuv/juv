//! `juv bytecode` — E2 cont. v0: linearizes the GSP into an op
//! listing per function (shape of the coming VM's bytecode — execution
//! stays interpreter/C today). Each fn = `FN n(params)` then
//! ops postfixées : `PUSH`/`LOAD`/`STORE`/`BINOP`/`CALL`/`RET`…

use juv_gsp::{Graph, NodeId, NodeKind};

/// `juv bytecode <file.juv>` → op listing on stdout.
pub fn bytecode(path: Option<&String>) -> i32 {
    let Some(path) = path else {
        eprintln!("{}", juv_rt::terr!(".juv file missing", "fichier .juv manquant"));
        return 2;
    };
    match crate::cmd::load(path) {
        Ok((g, root)) => {
            let mut out = String::new();
            ops(&g, root, &mut out, 0);
            print!("{out}");
            0
        }
        Err(code) => code,
    }
}

fn pad(w: &mut String, n: usize) {
    w.push_str(&"  ".repeat(n));
}

/// One op per line; complex sub-nodes (unlisted) fall into
/// the trailing `{:?}` — v0 listing, not silent.
fn ops(g: &Graph, id: NodeId, w: &mut String, ind: usize) {
    use NodeKind::*;
    pad(w, ind);
    match g.kind(id) {
        Int(i) => *w += &format!("PUSH {i}\n"),
        Float(b) => *w += &format!("PUSHF {}\n", f64::from_bits(*b)),
        Str(s) => *w += &format!("PUSHS {s:?}\n"),
        Bool(b) => *w += &format!("PUSHB {b}\n"),
        NoneLit => *w += "PUSHN\n",
        Ident(n) => *w += &format!("LOAD {n}\n"),
        List(items) => {
            for i in items {
                ops(g, *i, w, ind);
            }
            pad(w, ind);
            *w += &format!("LIST {}\n", items.len());
        }
        Binary { op, lhs, rhs } => {
            ops(g, *lhs, w, ind);
            ops(g, *rhs, w, ind);
            pad(w, ind);
            *w += &format!("BINOP {op}\n");
        }
        Unary { op, operand } => {
            ops(g, *operand, w, ind);
            pad(w, ind);
            *w += &format!("UNOP {op}\n");
        }
        Call { func, args } => {
            ops(g, *func, w, ind);
            for a in args {
                ops(g, *a, w, ind);
            }
            pad(w, ind);
            *w += &format!("CALL {}\n", args.len());
        }
        Index { obj, index } => {
            ops(g, *obj, w, ind);
            ops(g, *index, w, ind);
            pad(w, ind);
            *w += "INDEX\n";
        }
        FnDef { name, params, body, .. } => {
            *w += &format!("FN {name}({})\n", params.join(","));
            for s in body {
                ops(g, *s, w, ind + 1);
            }
            pad(w, ind);
            *w += "ENDFN\n";
        }
        Return(e) => {
            ops(g, *e, w, ind);
            pad(w, ind);
            *w += "RET\n";
        }
        Assign { name, value, .. } => {
            ops(g, *value, w, ind);
            pad(w, ind);
            *w += &format!("STORE {name}\n");
        }
        If { arms, else_ } => {
            *w += "IF\n";
            for a in arms {
                ops(g, *a, w, ind + 1);
            }
            if !else_.is_empty() {
                pad(w, ind);
                *w += "ELSE\n";
                for s in else_ {
                    ops(g, *s, w, ind + 1);
                }
            }
            pad(w, ind);
            *w += "ENDIF\n";
        }
        While { cond, body, .. } => {
            *w += "LOOP\n";
            ops(g, *cond, w, ind + 1);
            for s in body {
                ops(g, *s, w, ind + 1);
            }
            pad(w, ind);
            *w += "ENDLOOP\n";
        }
        For { vars, iter, body, .. } => {
            *w += &format!("FOR {}\n", vars.join(","));
            ops(g, *iter, w, ind + 1);
            for s in body {
                ops(g, *s, w, ind + 1);
            }
            pad(w, ind);
            *w += "ENDFOR\n";
        }
        Requires(b) | Ensures(b) | State(b) => {
            *w += &format!(
                "{}\n",
                if matches!(g.kind(id), Requires(_)) {
                    "REQUIRES"
                } else if matches!(g.kind(id), Ensures(_)) {
                    "ENSURES"
                } else {
                    "STATE"
                }
            );
            for s in b {
                ops(g, *s, w, ind + 1);
            }
        }
        Break => *w += "BRK\n",
        Continue => *w += "CONT\n",
        Pass => *w += "PASS\n",
        Raise(e) => {
            ops(g, *e, w, ind);
            pad(w, ind);
            *w += "RAISE\n";
        }
        NodeKind::Module(body) | NodeKind::Seq { body } => {
            for s in body {
                ops(g, *s, w, ind);
            }
        }
        ExprStmt(e) => ops(g, *e, w, ind),
        other => *w += &format!("{other:?}\n"),
    }
}
