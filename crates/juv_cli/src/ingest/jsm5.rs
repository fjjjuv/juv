//! Méthodes regex JS → builtins `jre_*`/`j*` (`jsm::method`) :
//! `re.test(s)`→`jre_test`, `re.exec(s)`→`jre_exec`,
//! `s.match(re)`→`jmatch` (g→entiers, sinon exec-list),
//! `s.matchAll(re)`→`jmatchall`, `s.search(re)`→`jsearch`,
//! `s.replace`/`replaceAll`→`jreplace`/`jreplaceall` (regex ou
//! littéral — le runtime tranche), `s.split(sep)`→`jsplit`.

use super::jsm::{args2, ncall};
use juv_eval::json_parse::Json;

/// `recv.m(…)` → le builtin `jre_*`/`j*` correspondant.
pub fn rem(recv: Json, m: &str, a: &[Json]) -> Json {
    ncall(
        match m {
            "test" => "jre_test",
            "exec" => "jre_exec",
            "match" => "jmatch",
            "matchAll" => "jmatchall",
            "search" => "jsearch",
            "replace" => "jreplace",
            "replaceAll" => "jreplaceall",
            _ => "jsplit",
        },
        args2(recv, a),
    )
}
