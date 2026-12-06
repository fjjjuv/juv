//! Types du sous-ensemble compilable + signatures de trace.
//!
//! ABI universelle : tout paramètre et tout retour passent dans un
//! slot `int64_t` — Int/Bool directement, Float en bit-pattern
//! (`juv_i2d`/`juv_d2i`), listes = pointeur vers un buffer
//! `[len:i64 | données]` préparé par l'appelant (lecture seule v0).

/// Type d'un paramètre, d'une variable ou d'un retour compilé.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Ty {
    Int,
    Float,
    Bool,
    /// `list<int>` — buffer i64 `[len | data]` (lecture seule v0).
    ListI,
    /// `list<float>` — buffer f64 `[len | data]` (idem).
    ListF,
    /// `list<bool>` — buffer i64 0/1 (idem).
    ListB,
    /// `-> none` (foreign) : le i64 retourné est ignoré.
    Void,
    /// `-> str` (foreign) : retour = `char*` C copié en String Juv.
    CStr,
    /// `list<str>` — buffer de `char*` (même en-tête).
    ListS,
    /// `set<int>` — même buffer `[err|len|cap|data]`, lecture seule
    /// (`RtKey` n'a pas de float → pas de `set<float>`).
    SetI,
    /// `set<str>` — idem, slots `char*` triés.
    SetS,
    /// Dicts — buffer paires entrelacées `[err|len|cap | k0,v0,…]`
    /// trié par clé (`BTreeMap`) : `DII`=int→int, `DIF`=int→float
    /// (bits), `DSI`=str(`char*`)→int, `DSF`=str→float.
    DII,
    DIF,
    DSI,
    DSF,
}

/// Annotation `-> ty` d'une déclaration `foreign` → `Ty`.
/// `none`/absent → `Void`. Inconnu → `None` (erreur à la décl).
pub fn parse_foreign_ret(s: Option<&str>) -> Option<Ty> {
    Some(match s.unwrap_or("none") {
        "int" => Ty::Int,
        "float" => Ty::Float,
        "bool" => Ty::Bool,
        "str" => Ty::CStr,
        "none" => Ty::Void,
        _ => return None,
    })
}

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
/// type non numérique (`str`, `list` nu, `dict`…) → `None`.
pub fn parse_sig(sig: &str) -> Option<Vec<Ty>> {
    if sig.is_empty() {
        return Some(Vec::new());
    }
    split_top(sig)
        .into_iter()
        .map(|t| match t {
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
            "dict<str,int>" => Some(Ty::DSI),
            "dict<str,float>" => Some(Ty::DSF),
            "str" => Some(Ty::CStr),
            _ => None,
        })
        .collect()
}

/// `t` est-il un scalaire numérique (arithmétique/comparaison) ?
pub fn is_num(t: Ty) -> bool {
    matches!(t, Ty::Int | Ty::Float | Ty::Bool)
}

/// `t` est-il une liste ou un set itérable ? → type de l'élément
/// (`for x in s` — sets compris : le buffer a le même layout).
pub fn elem(t: Ty) -> Option<Ty> {
    match t {
        Ty::ListI | Ty::SetI => Some(Ty::Int),
        Ty::ListF => Some(Ty::Float),
        Ty::ListB => Some(Ty::Bool),
        Ty::ListS | Ty::SetS => Some(Ty::CStr),
        _ => None,
    }
}

/// `t` est-il un dict ? → `(type_clé, type_valeur)` — clé Int/CStr,
/// valeur Int/Float (slots i64 ; str/bool en valeur = v1).
pub fn dkv(t: Ty) -> Option<(Ty, Ty)> {
    match t {
        Ty::DII => Some((Ty::Int, Ty::Int)),
        Ty::DIF => Some((Ty::Int, Ty::Float)),
        Ty::DSI => Some((Ty::CStr, Ty::Int)),
        Ty::DSF => Some((Ty::CStr, Ty::Float)),
        _ => None,
    }
}

/// Jointure de deux types numériques (ternaire, expressions) :
/// le type résultant en C après promotions. Bool compte comme Int
/// pour l'arithmétique (Python : `True + True == 2`).
/// Listes : `join` n'est jamais appelé dessus (is_num gardé amont).
pub fn join(a: Ty, b: Ty) -> Ty {
    use Ty::*;
    match (a, b) {
        (Float, _) | (_, Float) => Float,
        (Int, _) | (_, Int) => Int,
        (CStr, CStr) => CStr,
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
