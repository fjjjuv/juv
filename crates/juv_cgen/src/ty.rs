//! Types of the compilable subset + trace signatures.
//!
//! Universal ABI: every parameter and return passes in an
//! slot `int64_t` — Int/Bool directement, Float en bit-pattern
//! (`juv_i2d`/`juv_d2i`), lists = pointer to a buffer
//! `[len:i64 | data]` prepared by the caller (read-only v0).

/// Type of a parameter, variable or compiled return.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Ty {
    Int,
    Float,
    Bool,
    /// `list<int>` — i64 buffer `[len | data]` (read-only v0).
    ListI,
    /// `list<float>` — f64 buffer `[len | data]` (same).
    ListF,
    /// `list<bool>` — buffer i64 0/1 (idem).
    ListB,
    /// `-> none` (foreign): the returned i64 is ignored.
    Void,
    /// `-> str` (foreign): return = C `char*` copied to a Juv String.
    CStr,
    /// Declared `StructName` (`foreign "lib": struct Point(..)`):
    /// parameter or return = `i64*` pointer to the field
    /// slots — layout via `struct_fields(&'static name)`.
    Struct(&'static str),
    /// `list<str>` — `char*` buffer (same header).
    ListS,
    /// `set<int>` — same `[err|len|cap|data]` buffer, read-only
    /// (`RtKey` has no float → no `set<float>`).
    SetI,
    /// `set<str>` — same, sorted `char*` slots.
    SetS,
    /// Dicts — interleaved pairs buffer `[err|len|cap | k0,v0,…]`
    /// sorted by key (`BTreeMap`). `D`+key(`I`nt/`S`tr)+value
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

/// `-> ty` annotation of a `foreign` declaration → `Ty`.
/// `none`/absent → `Void`. Unknown → `None` (error at decl).
pub fn parse_foreign_ret(s: Option<&str>) -> Option<Ty> {
    Some(match s.unwrap_or("none") {
        "int" => Ty::Int,
        "float" => Ty::Float,
        "bool" => Ty::Bool,
        "str" => Ty::CStr,
        "none" => Ty::Void,
        // Declared struct name (`foreign "lib": struct Point(...)`)
        // → field pointer decoded as Dict.
        other if crate::structs::struct_fields(other).is_some() => {
            Ty::Struct(Box::leak(other.to_string().into_boxed_str()))
        }
        _ => return None,
    })
}

/// Is `t` a numeric scalar (arithmetic/comparison)?
pub fn is_num(t: Ty) -> bool {
    matches!(t, Ty::Int | Ty::Float | Ty::Bool)
}

/// Is `t` an iterable list or set? → element type
/// (`for x in s` — sets included: the buffer has the same layout).
pub fn elem(t: Ty) -> Option<Ty> {
    match t {
        Ty::ListI | Ty::SetI => Some(Ty::Int),
        Ty::ListF => Some(Ty::Float),
        Ty::ListB => Some(Ty::Bool),
        Ty::ListS | Ty::SetS => Some(Ty::CStr),
        _ => None,
    }
}

/// Is `t` a dict? → `(key_type, value_type)` — Int/CStr key,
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

/// Join of two numeric types (ternary, expressions):
/// the resulting C type after promotions. Bool counts as Int
/// for arithmetic (Python: `True + True == 2`).
/// Lists: `join` is never called on them (is_num guarded upstream).
pub fn join(a: Ty, b: Ty) -> Ty {
    use Ty::*;
    match (a, b) {
        (Float, _) | (_, Float) => Float,
        (Int, _) | (_, Int) => Int,
        (CStr, CStr) => CStr,
        _ => Bool,
    }
}
