//! Ops binaires Lua — extrait de `lpe.rs` : table `(lbp, rbp)`
//! par op (`bp`) + `apply` (`or`/`and` → `BoolOp`, comparaisons
//! → `cmp`, bitwise → builtins, `..` → concat `str`+`+`).

use super::ncall;
use super::super::jsj::{bin, cmp, js, obj};
use super::super::jsl::T;
use super::super::lp::P;
use juv_eval::json_parse::Json;

/// `(lbp, rbp)` per op; `None` = not a binary op.
pub(super) fn bp(p: &P) -> Option<(u8, u8, &'static str)> {
    let (k, o) = if let T::Id(k) = p.peek() {
        (k.as_str(), "")
    } else if let T::Op(o) = p.peek() {
        ("", *o)
    } else {
        ("", "")
    };
    Some(match (k, o) {
        ("or", _) => (1, 2, "or"),
        ("and", _) => (3, 4, "and"),
        (_, "<") => (5, 6, "Lt"), (_, ">") => (5, 6, "Gt"),
        (_, "<=") => (5, 6, "LtE"), (_, ">=") => (5, 6, "GtE"),
        (_, "==") => (5, 6, "Eq"), (_, "~=") => (5, 6, "NotEq"),
        (_, "|") => (7, 8, "bor"), (_, "~") => (9, 10, "bxor"),
        (_, "&") => (11, 12, "band"),
        (_, "<<") => (13, 14, "shl"), (_, ">>") => (13, 14, "shr"),
        (_, "..") => (15, 15, "cat"),
        (_, "+") => (17, 18, "Add"), (_, "-") => (17, 18, "Sub"),
        (_, "*") => (19, 20, "Mult"), (_, "/") => (19, 20, "Div"),
        (_, "//") => (19, 20, "FloorDiv"), (_, "%") => (19, 20, "Mod"),
        (_, "^") => (23, 22, "Pow"),
        _ => return None,
    })
}

/// Applies binary op `k` to `l`,`r` (Concat via `str()`+`+`).
pub(super) fn apply(k: &str, l: Json, r: Json) -> Json {
    match k {
        "or" | "and" => obj("BoolOp", &[
            ("op", js(if k == "or" { "Or" } else { "And" })),
            ("vals", Json::Arr(vec![l, r]))]),
        "Lt" | "Gt" | "LtE" | "GtE" | "Eq" | "NotEq" => cmp(l, k, r),
        "bor" | "band" | "bxor" | "shl" | "shr" => {
            ncall(k, vec![l, r])
        }
        "cat" => bin(ncall("str", vec![l]), "Add", ncall("str", vec![r])),
        _ => bin(l, k, r),
    }
}
