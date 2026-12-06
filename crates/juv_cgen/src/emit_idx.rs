//! Indexation native : `xs[i]` sur buffers `[err|len|cap|data]`
//! (listes — lecture bornée, négatif = depuis la fin, hors-limites
//! → `err=1`) et `d[k]` sur paires dict (clé absente → `err=1`).
//! Les helpers `c_escape`/`dindex` sont mutualisés ici.

use crate::emit_expr::expr;
use crate::emit_stmt::Ctx;
use crate::ty::Ty;
use juv_gsp::NodeId;

/// Chaîne Juv → corps de littéral C (UTF-8 brut ; `\"` `\\` `\n`
/// `\r` `\t`, autres contrôles en octal `\ooo`).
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
/// indexable en natif (str, set, slice… → interprété).
pub(crate) fn index(
    ctx: &Ctx,
    obj: NodeId,
    index: NodeId,
) -> Option<(String, Ty)> {
    let (o, ot) = expr(ctx, obj)?;
    let (i, it) = expr(ctx, index)?;
    // Struct foreign : `p["champ"]` → slot déclaré du layout
    // (str opaque — refus v0 ; float = bit-pattern décodé).
    if let Ty::Struct(sn) = ot {
        let juv_gsp::NodeKind::Str(f) = ctx.g.kind(index) else {
            return None;
        };
        let fs = crate::structs::struct_fields(sn)?;
        let ix = fs.iter().position(|(n, _)| n == f)?;
        let ft = fs[ix].1;
        if ft == Ty::CStr {
            return None;
        }
        let slot = format!("((int64_t*)({o}))[{ix}]");
        return Some(if ft == Ty::Float {
            (format!("juv_i2d({slot})"), Ty::Float)
        } else {
            (slot, ft)
        });
    }
    // Dict : la clé est typée par le dict (int ou char*).
    if let Some(r) = crate::emit_dict::dindex(&o, ot, &i, it) {
        return Some(r);
    }
    if it != Ty::Int {
        return None;
    }
    // index négatif = depuis la fin (sémantique Juv/Python)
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
