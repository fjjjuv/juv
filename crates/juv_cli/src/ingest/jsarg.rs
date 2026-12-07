//! `arguments` JS (`function f(…) { … arguments … }`) : quand le
//! corps y réfère, signature → `def f(*arguments):` + prologue
//! `a_i = jget(arguments, i)` (absent → none = `undefined` ;
//! défaut `d` → `(d if jget(…) is none else jget(…))`) et
//! `r = arguments[n:]` pour `...r`. Flèches exclues (JS : elles
//! n'ont pas de `arguments` propre).

use super::jsj::{assign, call, cmp, jn, name, obj};
use juv_eval::json_parse::Json;

/// `arguments` référencé dans l'arbre — les Fn/Lambda imbriqués
/// ont le leur (frontière : on ne descend pas dedans).
fn uses(j: &Json) -> bool {
    let t = super::pyexpr::tag(j);
    if t == "Fn" || t == "Lambda" {
        return false;
    }
    match j {
        Json::Obj(m) => {
            (t == "Name" && super::pyexpr::s(j, "id") == "arguments")
                || m.values().any(uses)
        }
        Json::Arr(a) => a.iter().any(uses),
        _ => false,
    }
}

/// Réécrit `(args, defs, star, body)` si `arguments` est utilisé.
pub fn apply(
    args: Vec<String>,
    defs: Vec<Json>,
    star: Option<String>,
    body: Vec<Json>,
) -> (Vec<String>, Vec<Json>, Option<String>, Vec<Json>) {
    if !body.iter().any(uses) {
        return (args, defs, star, body);
    }
    let na = args.len();
    let jg = |i: usize| {
        call(name("jget"), vec![name("arguments"),
            obj("Const", &[("v", jn(i as f64))])])
    };
    let mut pre: Vec<Json> = args
        .iter()
        .enumerate()
        .map(|(i, a)| {
            // `defs` alignés à la fin des args (AST-Python).
            let v = if i >= na - defs.len() {
                let d = defs[i - (na - defs.len())].clone();
                let n = obj("Const", &[("v", Json::Null)]);
                obj("IfExp", &[("test", cmp(jg(i), "Is", n)),
                    ("b", d), ("o", jg(i))])
            } else {
                jg(i)
            };
            assign(name(a), v)
        })
        .collect();
    if let Some(r) = &star {
        pre.push(assign(name(r), obj("Sub", &[
            ("v", name("arguments")),
            ("s", obj("Slice", &[
                ("lo", obj("Const", &[("v", jn(na as f64))])),
                ("hi", Json::Null),
                ("st", Json::Null)]))])));
    }
    pre.extend(body);
    (vec![], vec![], Some("arguments".into()), pre)
}
