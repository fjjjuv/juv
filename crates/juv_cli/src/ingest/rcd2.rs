//! Items Rust : `struct`→`class` (init champs `=none` + méthodes
//! `impl` pré-scannées), `impl` (intrinsèque → class si struct
//! inconnu, trait `impl T for U` → sauté). Autres items → `rcd3`.

use super::jsj::{assign, attr, name, obj, js};
use super::jsl::T;
use super::rc::P;
use juv_eval::json_parse::Json;

/// `Fn` avec `defs` alignés sur la fin des args.
pub(super) fn fn_defs(
    nm: &str,
    args: Vec<String>,
    defs: Vec<Json>,
    b: Vec<Json>,
) -> Json {
    obj("Fn", &[("name", js(nm)),
        ("args", Json::Arr(args.iter().map(|a| js(a)).collect())),
        ("defs", Json::Arr(defs)),
        ("star", Json::Null), ("kw", Json::Null),
        ("body", Json::Arr(b)), ("decs", Json::Arr(vec![]))])
}

/// `pub` éventuel en position interne (`struct`/`impl`).
pub(super) fn pub_qual(p: &mut P) -> Result<(), String> {
    if p.kw("pub") {
        p.i += 1;
        if p.at_p(b'(') {
            let _ = p.skip_bal(b'(');
        }
    }
    Ok(())
}

/// `struct N<…> { pub f: T, … }` / `struct N;` → `class N`.
/// `struct N(T,T)` tuple → refusé v0.
pub fn struct_(p: &mut P) -> Result<Vec<Json>, String> {
    p.i += 1;
    let T::Id(n) = p.bump() else {
        return Err("nom de struct attendu".into());
    };
    if p.at_op("<") {
        let _ = p.skip_bal(b'<');
    }
    let mut fs = vec![];
    p.nl();
    if p.at_p(b'{') {
        p.i += 1;
        fs = super::rct::fields(p)?;
        p.p(b'}')?;
    } else if p.at_p(b'(') {
        return Err("tuple-struct non supporté (v0)".into());
    }
    p.semi();
    p.structs.insert(n.clone(), fs.clone());
    Ok(vec![class_obj(p, &n, &fs)?])
}

/// `class N` = `init` (champs `=none`) + méthodes `impl` scannées.
fn class_obj(p: &mut P, n: &str, fs: &[String]) -> Result<Json, String> {
    let mut args = vec!["self".to_string()];
    args.extend(fs.iter().cloned());
    let init_body: Vec<Json> = fs
        .iter()
        .map(|f| assign(attr(name("self"), f), name(f)))
        .collect();
    let defs: Vec<Json> =
        fs.iter().map(|_| obj("Const", &[("v", Json::Null)])).collect();
    let mut body = vec![fn_defs("init", args, defs, init_body)];
    p.imps.push(n.to_string());
    for (lo, hi) in p.impls.remove(n).unwrap_or_default() {
        let save = p.i;
        p.i = lo;
        body.extend(impl_members(p, hi)?);
        p.i = save;
    }
    p.imps.pop();
    Ok(class(n, body))
}

/// Corps `impl` : membres `pub`/`fn` jusqu'à `}` ou `hi`.
fn impl_members(p: &mut P, hi: usize) -> Result<Vec<Json>, String> {
    let mut body = vec![];
    while p.i < hi && !p.at_p(b'}') {
        p.semi();
        p.attrs();
        p.semi();
        if p.i >= hi || p.at_p(b'}') {
            break;
        }
        if p.kw("pub") {
            pub_qual(p)?;
        }
        if p.kw("fn") {
            body.extend(super::rcd::func(p)?);
        } else {
            return Err(format!(
                "membre `impl` non supporté : {:?}",
                p.peek()
            ));
        }
    }
    Ok(body)
}

/// `impl N {…}` isolé : struct connu → déjà émis (skip) ; sinon
/// `class N` avec méthodes (pas d'init champs).
pub fn impl_(p: &mut P) -> Result<Vec<Json>, String> {
    p.i += 1;
    if p.at_op("<") {
        let _ = p.skip_bal(b'<');
    }
    let T::Id(ty) = p.bump() else {
        return Err("type `impl` attendu".into());
    };
    while !p.at_p(b'{') {
        if p.kw("for") {
            let _ = p.skip_bal(b'{');
            return Ok(vec![]); // trait impl — sauté
        }
        p.i += 1;
    }
    if p.structs.contains_key(&ty) {
        let _ = p.skip_bal(b'{'); // déjà fusionné à la décl
        return Ok(vec![]);
    }
    // struct non déclarée ici → class méthodes-seules
    p.i += 1; // `{`
    p.imps.push(ty.clone());
    let body = impl_members(p, usize::MAX)?;
    p.i += 1; // `}`
    p.imps.pop();
    Ok(vec![class(&ty, body)])
}

/// Nœud `Class` simple (sans bases ni décs).
fn class(n: &str, body: Vec<Json>) -> Json {
    obj("Class", &[("name", js(n)), ("bases", Json::Arr(vec![])),
        ("body", Json::Arr(body)), ("decs", Json::Arr(vec![]))])
}

