//! Dunders Python → noms de méthodes juv (conventions natives :
//! `init`, `str`, `enter`, `exit` existaient déjà — les protocoles
//! `len`/`contains`/`getitem`/`setitem`/`delitem`/`iter`, les ops
//! arithmétiques et réfléchies, les comparaisons, `call`, `neg`,
//! `int`/`float`/`abs`/`bool` sont câblés au runtime, voir
//! `juv_eval/src/dunder.rs`). Les dunders non listés restent
//! inchangés (`__name__`, `__dict__`, `__getattr__`…).

/// `__len__` → `Some("len")`, … — `None` si pas de convention juv.
pub(crate) fn name(n: &str) -> Option<&'static str> {
    Some(match n {
        "__init__" => "init",
        "__str__" | "__repr__" => "str",
        "__enter__" => "enter",
        "__exit__" => "exit",
        "__len__" => "len",
        "__iter__" => "iter",
        "__next__" => "next",
        "__contains__" => "contains",
        "__getitem__" => "getitem",
        "__setitem__" => "setitem",
        "__delitem__" => "delitem",
        "__call__" => "call",
        "__neg__" => "neg",
        "__abs__" => "abs",
        "__bool__" => "bool",
        "__int__" => "int",
        "__float__" => "float",
        "__add__" => "add",
        "__sub__" => "sub",
        "__mul__" => "mul",
        "__truediv__" | "__div__" => "div",
        "__floordiv__" => "floordiv",
        "__mod__" => "mod",
        "__pow__" => "pow",
        "__radd__" => "radd",
        "__rsub__" => "rsub",
        "__rmul__" => "rmul",
        "__rtruediv__" | "__rdiv__" => "rdiv",
        "__rfloordiv__" => "rfloordiv",
        "__rmod__" => "rmod",
        "__rpow__" => "rpow",
        "__eq__" => "eq",
        "__ne__" => "ne",
        "__lt__" => "lt",
        "__le__" => "le",
        "__gt__" => "gt",
        "__ge__" => "ge",
        _ => return None,
    })
}
