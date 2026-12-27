//! Items Rust : `struct`→`class` (init champs `=none` + méthodes
//! pre-scanned `impl`s), `impl` (intrinsic → class if struct
//! unknown, `impl T for U` trait → skipped). Other items → `rcd3`.

use super::jsj::{assign, attr, name, obj, js};
use super::jsl::T;
use super::rc::P;
use juv_eval::json_parse::Json;

/// `Fn` with `defs` aligned to the end of args.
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
        return Err(juv_rt::terr!("struct name expected", "nom de struct attendu"));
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
        return Err(juv_rt::terr!("tuple-struct not supported (v0)", "tuple-struct non supporté (v0)"));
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

/// `impl` body: `pub`/`fn` members until `}` or `hi`.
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
            return Err(juv_rt::terr!(
                "unsupported `impl` member: {:?}", "membre `impl` non supporté : {:?}",
                p.peek()
            ));
        }
    }
    Ok(body)
}

/// Isolated `impl N {…}`: known struct → already emitted (skip);
/// else `class N` with methods (no field init).
pub fn impl_(p: &mut P) -> Result<Vec<Json>, String> {
    p.i += 1;
    if p.at_op("<") {
        let _ = p.skip_bal(b'<');
    }
    let T::Id(ty) = p.bump() else {
        return Err(juv_rt::terr!("type `impl` expected", "type `impl` attendu"));
    };
    let mut is_trait = false;
    while !p.at_p(b'{') && !matches!(p.peek(), T::Eof) {
        if p.kw("for") {
            is_trait = true;
        }
        p.i += 1;
    }
    if is_trait {
        let _ = p.skip_bal(b'{'); // `impl T for U {…}` — sauté
        return Ok(vec![]);
    }
    if p.structs.contains_key(&ty) {
        let _ = p.skip_bal(b'{'); // already fused to the decl
        return Ok(vec![]);
    }
    // struct not declared here → methods-only class
    p.i += 1; // `{`
    p.imps.push(ty.clone());
    let body = impl_members(p, usize::MAX)?;
    p.i += 1; // `}`
    p.imps.pop();
    Ok(vec![class(&ty, body)])
}

/// Simple `Class` node (no bases or decs).
fn class(n: &str, body: Vec<Json>) -> Json {
    obj("Class", &[("name", js(n)), ("bases", Json::Arr(vec![])),
        ("body", Json::Arr(body)), ("decs", Json::Arr(vec![]))])
}

