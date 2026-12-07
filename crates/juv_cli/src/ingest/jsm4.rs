//! Map/Set JS (`jsm2::inst`) : `m.set`/`get`/`has`/`add`/`delete`/
//! `.size` — ces noms peuvent aussi être des méthodes de classe
//! : chaque désucre est **gardé par `type(recv)`** (dict/set →
//! builtin, sinon appel d'attribut ordinaire).

use super::jsj::{call, cmp, js, name, obj};
use super::jsm::{ncall, one};
use juv_eval::json_parse::Json;

/// `(builtin si type(recv) ∈ kinds sinon recv.m(args))` — garde
/// de type à l'exécution, repli sur l'appel d'attribut.
pub fn dual(recv: Json, m: &str, a: &[Json], kinds: &[&str], mk: Json) -> Json {
    let t = call(name("type"), vec![recv.clone()]);
    let tst = if kinds.len() == 1 {
        cmp(t, "Eq", obj("Const", &[("v", js(kinds[0]))]))
    } else {
        let ks = kinds.iter()
            .map(|k| obj("Const", &[("v", js(k))])).collect();
        cmp(t, "In", obj("List", &[("elts", Json::Arr(ks))]))
    };
    let meth = call(obj("Attr", &[("v", recv), ("a", js(m))]), a.to_vec());
    obj("IfExp", &[("test", tst), ("b", mk), ("o", meth)])
}

/// `.size` en PROP (pas d'appel) : dict/set → `len`, sinon
/// `recv["size"]` (attribut ordinaire).
pub fn sizep(recv: Json, nm: &str) -> Json {
    let t = call(name("type"), vec![recv.clone()]);
    let ks = ["dict", "set"].iter()
        .map(|k| obj("Const", &[("v", js(k))])).collect();
    obj("IfExp", &[
        ("test", cmp(t, "In", obj("List", &[("elts", Json::Arr(ks))]))),
        ("b", ncall("len", vec![recv.clone()])),
        ("o", obj("Sub", &[("v", recv), ("s", obj("Const", &[("v", js(nm))]))])),
    ])
}

/// `m.set(k, v)` (Map) → `(m if update(m, {k: v}) is none else m)`
/// — mute ET rend m ; `add`/`delete` idem via `add`/`del`/`discard`.
pub fn mset(recv: Json, a: &[Json], m: &str) -> Result<Json, String> {
    let n = obj("Const", &[("v", Json::Null)]);
    let v = one(a, m)?;
    Ok(match m {
        "set" => {
            let d = obj("Dict", &[("ks", Json::Arr(vec![v])),
                ("vs", Json::Arr(vec![a.get(1).cloned().unwrap_or(Json::Null)]))]);
            let mk = obj("IfExp", &[("test", cmp(ncall("update",
                vec![recv.clone(), d]), "Is", n)),
                ("b", recv.clone()), ("o", recv.clone())]);
            dual(recv, m, a, &["dict"], mk)
        }
        "add" => {
            let mk = obj("IfExp", &[("test", cmp(ncall("add",
                vec![recv.clone(), v]), "Is", n)),
                ("b", recv.clone()), ("o", recv.clone())]);
            dual(recv, m, a, &["set"], mk)
        }
        _ => {
            let del = super::jse3::delete_of(obj("Sub",
                &[("v", recv.clone()), ("s", v.clone())]))?;
            let (t_, f_) = (
                obj("Const", &[("v", Json::Bool(true))]),
                obj("Const", &[("v", Json::Bool(false))]),
            );
            let dsc = obj("IfExp", &[("test", cmp(ncall("discard",
                vec![recv.clone(), v]), "Is", n)), ("b", t_), ("o", f_)]);
            // dict → `del` ; set → `discard` ; autre → `m.delete(k)`.
            let is_set = cmp(call(name("type"), vec![recv.clone()]), "Eq",
                obj("Const", &[("v", js("set"))]));
            let meth = call(obj("Attr", &[("v", recv.clone()), ("a", js(m))]),
                a.to_vec());
            let inner = obj("IfExp",
                &[("test", is_set), ("b", dsc), ("o", meth)]);
            let is_dict = cmp(call(name("type"), vec![recv]), "Eq",
                obj("Const", &[("v", js("dict"))]));
            obj("IfExp", &[("test", is_dict), ("b", del), ("o", inner)])
        }
    })
}
