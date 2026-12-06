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
    /// `NomDeStruct` déclaré (`foreign "lib": struct Point(..)`) :
    /// paramètre ou retour = pointeur `i64*` sur les slots de
    /// champs — layout via `struct_fields(&'static nom)`.
    Struct(&'static str),
    /// `list<str>` — buffer de `char*` (même en-tête).
    ListS,
    /// `set<int>` — même buffer `[err|len|cap|data]`, lecture seule
    /// (`RtKey` n'a pas de float → pas de `set<float>`).
    SetI,
    /// `set<str>` — idem, slots `char*` triés.
    SetS,
    /// Dicts — buffer paires entrelacées `[err|len|cap | k0,v0,…]`
    /// trié par clé (`BTreeMap`). `D`+clé(`I`nt/`S`tr)+valeur
    /// (`I`nt/`F`loat bits/`S`tr `char*`/`B`ool 0-1).
    DII,
    DIF,
    DIS,
    DIB,
    DSI,
    DSF,
    DSS,
    DSB,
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
        // Nom de struct déclaré (`foreign "lib": struct Point(...)`)
        // → pointeur de champs décodé en Dict.
        other if crate::structs::struct_fields(other).is_some() => {
            Ty::Struct(Box::leak(other.to_string().into_boxed_str()))
        }
        _ => return None,
    })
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
/// valeur Int/Float/CStr/Bool (slots i64 ; `char*` en bits).
pub fn dkv(t: Ty) -> Option<(Ty, Ty)> {
    match t {
        Ty::DII => Some((Ty::Int, Ty::Int)),
        Ty::DIF => Some((Ty::Int, Ty::Float)),
        Ty::DIS => Some((Ty::Int, Ty::CStr)),
        Ty::DIB => Some((Ty::Int, Ty::Bool)),
        Ty::DSI => Some((Ty::CStr, Ty::Int)),
        Ty::DSF => Some((Ty::CStr, Ty::Float)),
        Ty::DSS => Some((Ty::CStr, Ty::CStr)),
        Ty::DSB => Some((Ty::CStr, Ty::Bool)),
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
