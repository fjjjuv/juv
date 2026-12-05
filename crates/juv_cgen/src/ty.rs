//! Types du sous-ensemble compilable + signatures de trace.
//!
//! ABI universelle : tout paramètre et tout retour passent dans un
//! slot `int64_t` — Int/Bool directement, Float en bit-pattern
//! (`juv_i2d`/`juv_d2i` côté C). Extensible aux pointeurs (TMAD).

/// Type d'un paramètre, d'une variable ou d'un retour compilé.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Ty {
    Int,
    Float,
    Bool,
}

/// Parse une signature de trace `"int,float,bool"` → `Some(tys)` ;
/// tout type non numérique (`str`, `list`…) → `None` (fn refusée).
pub fn parse_sig(sig: &str) -> Option<Vec<Ty>> {
    if sig.is_empty() {
        return Some(Vec::new());
    }
    sig.split(',')
        .map(|t| match t {
            "int" => Some(Ty::Int),
            "float" => Some(Ty::Float),
            "bool" => Some(Ty::Bool),
            _ => None,
        })
        .collect()
}

/// Jointure de deux types numériques (ternaire, expressions) :
/// le type résultant en C après promotions. Bool compte comme Int
/// pour l'arithmétique (Python : `True + True == 2`).
pub fn join(a: Ty, b: Ty) -> Ty {
    use Ty::*;
    match (a, b) {
        (Float, _) | (_, Float) => Float,
        (Int, _) | (_, Int) => Int,
        _ => Bool,
    }
}

/// Type numérique pour l'arithmétique : Bool → Int.
pub fn num(t: Ty) -> Ty {
    match t {
        Ty::Bool => Ty::Int,
        t => t,
    }
}
