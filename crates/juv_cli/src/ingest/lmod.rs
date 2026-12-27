//! Tables de modules Lua (B22) : `string.*`/`math.*`/`table.*`/
//! `io.*`/`os.*` → builtins juv. Appliqué quand le receveur du
//! `.` est le nom du module (`string.format` → `cformat`).
//! Constantes (`math.pi`, `math.huge`) → `Const` direct ;
//! ops `jmath` → `Lambda(x → jmath(op, x))` (le suffixe
//! `(…)` appelle avec les args).

use super::jsj::{call, js, name, obj};
use juv_eval::json_parse::Json;

/// `math.<f>` → `lambda x,y?: jmath("<f>", x, y?)` — appelable.
fn jmath_lam(m: &str, nargs: usize) -> Json {
    let args: Vec<Json> = (0..nargs).map(|i| js(&format!("_a{i}"))).collect();
    let mut call_args = vec![obj("Const", &[("v", js(m))])];
    call_args.extend((0..nargs).map(|i| name(&format!("_a{i}"))));
    obj("Lambda", &[
        ("args", Json::Arr(args)),
        ("v", call(name("jmath"), call_args)),
    ])
}

/// `mod.member` → Json de remplacement, `None` = pas de mapping
/// (laisse `jget` → erreur `nom inconnu` à l'exécution).
pub(super) fn member(mdl: &str, m: &str) -> Option<Json> {
    Some(match mdl {
        "string" => match m {
            "format" => name("cformat"),
            "upper" => name("upper"), "lower" => name("lower"),
            "len" => name("len"),
            // `rep(s,n)` → `s * n` (comme `repeat` JS).
            "rep" => obj("Lambda", &[
                ("args", Json::Arr(vec![js("_s"), js("_n")])),
                ("v", super::jsj::bin(name("_s"), "Mult", name("_n"))),
            ]),
            "reverse" => name("reverse"),
            "find" => name("jsearch"), "byte" => name("ord"),
            "char" => name("chr"),
            _ => return None,
        },
        "math" => match m {
            "pi" => obj("Const",
                &[("v", Json::Num(std::f64::consts::PI))]),
            "huge" => obj("Const",
                &[("v", Json::Num(f64::INFINITY))]),
            "floor" => name("floor"), "ceil" => name("ceil"),
            "abs" => name("abs"), "sqrt" => name("sqrt"),
            "max" => name("max"), "min" => name("min"),
            "random" => jmath_lam("random", 0),
            "exp" => jmath_lam("exp", 1), "log" => jmath_lam("log", 1),
            "sin" => jmath_lam("sin", 1), "cos" => jmath_lam("cos", 1),
            "tan" => jmath_lam("tan", 1), "asin" => jmath_lam("asin", 1),
            "acos" => jmath_lam("acos", 1), "atan" => jmath_lam("atan", 1),
            "atan2" => jmath_lam("atan2", 2),
            _ => return None,
        },
        "table" => match m {
            "insert" => name("insert"), "remove" => name("remove"),
            "concat" => name("join"), "sort" => name("sort"),
            "unpack" => name("jseq"),
            _ => return None,
        },
        "io" => match m {
            "write" => name("rprint"), "read" => name("input"),
            "lines" => name("read_lines"),
            _ => return None,
        },
        "os" => match m {
            "time" => name("now"), "clock" => name("clock"),
            "getenv" => name("env_var"),
            "remove" => name("rm"), "rename" => name("mv"),
            _ => return None,
        },
        _ => return None,
    })
}
