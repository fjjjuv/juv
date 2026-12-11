//! Native indexing: `xs[i]` on `[err|len|cap|data]` buffers
//! (lists — bounded read, negative = from the end, out-of-bounds
//! → `err=1`) and `d[k]` on dict pairs (missing key → `err=1`).
//! The `c_escape`/`dindex` helpers are shared here.

use crate::emit_expr::expr;
use crate::emit_stmt::Ctx;
use crate::ty::Ty;
use juv_gsp::NodeId;

/// Juv string → C literal body (raw UTF-8; `\"` `\\` `\n`
/// `\r` `\t`, other controls in octal `\ooo`).
pub(crate) fn c_escape(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    for c in s.chars() {
        match c {
            '"' => out += "\\\"",
            '\\' => out += "\\\\",
            '\n' => out += "\\n",
            '\r' => out += "\\r",
            '\t' => out += "\\t",
            c if (c as u32) < 0x20 || c as u32 == 0x7f => {
                out += &format!("\\{:03o}", c as u32);
            }
            c => out.push(c),
        }
    }
    out
}

/// `Index { obj, index }` → `(code, Ty)` ; `None` = type non
/// indexable natively (str, set, slice… → interpreted).
pub(crate) fn index(
    ctx: &Ctx,
    obj: NodeId,
    index: NodeId,
) -> Option<(String, Ty)> {
    let (o, ot) = expr(ctx, obj)?;
    let (i, it) = expr(ctx, index)?;
    // Foreign struct: `p["field"]` → declared slot of the layout
    // (str = `char*` in the slot; float = decoded bit-pattern).
    if let Ty::Struct(sn) = ot {
        let juv_gsp::NodeKind::Str(f) = ctx.g.kind(index) else {
            return None;
        };
        let fs = crate::structs::struct_fields(sn)?;
        let ix = fs.iter().position(|(n, _)| n == f)?;
        let ft = fs[ix].1;
        let slot = format!("((int64_t*)({o}))[{ix}]");
        return Some(match ft {
            Ty::Float => (format!("juv_i2d({slot})"), Ty::Float),
            Ty::CStr => (format!("(char*)({slot})"), Ty::CStr),
            _ => (slot, ft),
        });
    }
    // Dict: the key is typed by the dict (int or char*).
    if let Some(r) = crate::emit_dict::dindex(&o, ot, &i, it) {
        return Some(r);
    }
    if it != Ty::Int {
        return None;
    }
    // negative index = from the end (Juv/Python semantics)
    let j = format!("(({i})<0?((int64_t*)({o}))[1]+({i}):({i}))");
    let ok = |v: &str| {
        format!("(({j})>=0&&({j})<((int64_t*)({o}))[1]?{v}:(((int64_t*)({o}))[0]=1,0))")
    };
    match ot {
        Ty::ListI => Some((ok(&format!("((int64_t*)({o}))[3+({j})]")), Ty::Int)),
        Ty::ListF => Some((
            ok(&format!("((double*)(({o})+3))[{j}]")),
            Ty::Float,
        )),
        Ty::ListB => Some((ok(&format!("((int64_t*)({o}))[3+({j})]")), Ty::Bool)),
        Ty::ListS => Some((
            ok(&format!(
                "((int64_t)((char**)((int64_t*)({o})+3))[{j}])"
            )),
            Ty::CStr,
        )),
        _ => None,
    }
}
