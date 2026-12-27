//! `jsm4` (suite) : garde `type(recv)` (`dual`), prop `.size`,
//! et `m.set`/`add`/`delete` (mute ET rend).

use super::jsj::{call, cmp, js, name, obj};
use super::jsm::{ncall, one};
use juv_eval::json_parse::Json;

/// `(builtin if type(recv) ∈ kinds else recv.m(args))` — runtime
/// type guard, fallback to the attribute call.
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

/// `.size` as PROP (no call): dict/set → `len`, else
/// `recv["size"]` (attribut ordinaire).
pub fn sizep(recv: Json, nm: &str) -> Json {
    let t = call(name("type"), vec![recv.clone()]);
    let ks = ["dict", "set"].iter()
        .map(|k| obj("Const", &[("v", js(k))])).collect();
    obj("IfExp", &[("test", cmp(t, "In",
            obj("List", &[("elts", Json::Arr(ks))]))),
        ("b", ncall("len", vec![recv.clone()])),
        ("o", obj("Sub", &[("v", recv),
            ("s", obj("Const", &[("v", js(nm))]))]))])
}

/// `m.set/add/delete` — mute ET rend : `(m if op(m,…) is none else m)`.
pub fn mset(recv: Json, a: &[Json], m: &str) -> Result<Json, String> {
    let n = obj("Const", &[("v", Json::Null)]);
    let v = one(a, m)?;
    Ok(match m {
        "set" => {
            let d = obj("Dict", &[("ks", Json::Arr(vec![v])),
                ("vs", Json::Arr(vec![a.get(1).cloned()
                    .unwrap_or_else(|| n.clone())]))]);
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
            let bt = || obj("Const", &[("v", Json::Bool(true))]);
            let bf = || obj("Const", &[("v", Json::Bool(false))]);
            let dsc = obj("IfExp", &[("test", cmp(ncall("discard",
                vec![recv.clone(), v]), "Is", n)), ("b", bt()), ("o", bf())]);
            // dict → `del` ; set → `discard` ; autre → `m.delete(k)`.
            let ty = |x: &Json, k: &str| cmp(call(name("type"),
                vec![x.clone()]), "Eq", obj("Const", &[("v", js(k))]));
            let meth = call(obj("Attr", &[("v", recv.clone()), ("a", js(m))]),
                a.to_vec());
            let inner = obj("IfExp",
                &[("test", ty(&recv, "set")), ("b", dsc), ("o", meth)]);
            obj("IfExp", &[("test", ty(&recv, "dict")),
                ("b", del), ("o", inner)])
        }
    })
}
