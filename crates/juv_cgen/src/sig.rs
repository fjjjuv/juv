//! Signatures de trace (`"int,list<int>"`…) → `Vec<Ty>`.

use crate::ty::Ty;

/// Split d'une signature au niveau top — les virgules INTERNES à
/// `dict<k,v>` ne séparent pas les params (le format joint les
/// types par `,` : `"dict<int,int>,int"` = 2 params).
fn split_top(sig: &str) -> Vec<&str> {
    let (mut out, mut st, mut d) = (Vec::new(), 0usize, 0i32);
    for (i, c) in sig.char_indices() {
        match c {
            '<' => d += 1,
            '>' => d -= 1,
            ',' if d == 0 => {
                out.push(&sig[st..i]);
                st = i + 1;
            }
            _ => {}
        }
    }
    out.push(&sig[st..]);
    out
}

/// Parse une signature de trace (`"int,list<int>"`…) → `Some(tys)` ;
/// type non numérique (`str` seul compilable, `list` nu…) → `None`.
pub fn parse_sig(sig: &str) -> Option<Vec<Ty>> {
    if sig.is_empty() {
        return Some(Vec::new());
    }
    split_top(sig)
        .into_iter()
        .map(|t| match t {
            // `struct:Nom` — layout déclaré par `foreign` (le
            // registre est peuplé à l'exécution du stmt, avant
            // tout appel → connu au moment du cristal).
            s if s.starts_with("struct:") => {
                let n = &s[7..];
                crate::structs::struct_fields(n)?;
                Some(Ty::Struct(Box::leak(n.to_string().into_boxed_str())))
            }
            "int" => Some(Ty::Int),
            "float" => Some(Ty::Float),
            "bool" => Some(Ty::Bool),
            "list<int>" => Some(Ty::ListI),
            "list<float>" => Some(Ty::ListF),
            "list<bool>" => Some(Ty::ListB),
            "list<str>" => Some(Ty::ListS),
            "set<int>" => Some(Ty::SetI),
            "set<str>" => Some(Ty::SetS),
            "dict<int,int>" => Some(Ty::DII),
            "dict<int,float>" => Some(Ty::DIF),
            "dict<int,str>" => Some(Ty::DIS),
            "dict<int,bool>" => Some(Ty::DIB),
            "dict<str,int>" => Some(Ty::DSI),
            "dict<str,float>" => Some(Ty::DSF),
            "dict<str,str>" => Some(Ty::DSS),
            "dict<str,bool>" => Some(Ty::DSB),
            "str" => Some(Ty::CStr),
            _ => None,
        })
        .collect()
}
