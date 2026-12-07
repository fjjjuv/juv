//! `continue` dans un case de switch → `raise _Lc_JCnt()` : le
//! `for _swo` factice du chemin drapeaux n'est pas une cible — le
//! raise traverse jusqu'au `try … except _Lc_JCnt: pass` enrobant le
//! corps de chaque vraie boucle (`wrap_loops`) ; `pass` absorbé =
//! itération suivante = `continue` JS.

use super::jsj::name;
use super::jslbl::{cls, raise, tryp};
use super::pyexpr::{get, tag};
use juv_eval::json_parse::Json;

/// `raise _Lc_JCnt()` / `class _Lc_JCnt` — `continue` dans un case
/// de switch (sentinelle + sa classe en tête de fichier).
pub fn jcnt_raise() -> Json {
    raise("JCnt", true)
}
pub fn jcnt_class() -> Json {
    cls("_Lc_JCnt")
}

/// `{"t":"Continue"}` → `raise _Lc_JCnt()` — SAUF corps de boucles
/// imbriquées (leur `continue` leur appartient).
pub fn cont_to_raise(ss: &mut Vec<Json>) {
    ss.iter_mut().for_each(walk);
}

fn walk(v: &mut Json) {
    match v {
        Json::Arr(a) => a.iter_mut().for_each(walk),
        Json::Obj(fs) => {
            let Some(Json::Str(t)) = fs.get("t").cloned() else { return };
            if t == "Continue" {
                *v = jcnt_raise();
                return;
            }
            let loop_ = t == "For" || t == "While"; // corps exempt
            for (k, x) in fs.iter_mut() {
                if !(loop_ && k == "body") {
                    walk(x);
                }
            }
        }
        _ => {}
    }
}

/// Vrai si l'arbre contient un `raise _Lc_JCnt()`.
fn has_jcnt(v: &Json) -> bool {
    match v {
        Json::Obj(fs) => {
            let hit = tag(v) == "Raise"
                && matches!(get(v, "v"), Some(c) if tag(c) == "Call"
                    && matches!(get(c, "f"), Some(f)
                        if matches!(get(f, "id"), Some(Json::Str(n))
                            if n == "_Lc_JCnt")));
            hit || fs.values().any(has_jcnt)
        }
        Json::Arr(a) => a.iter().any(has_jcnt),
        _ => false,
    }
}

/// `try … except _Lc_JCnt: pass` autour du corps de chaque boucle
/// contenant un `raise _Lc_JCnt()` (sauf `_swo` factice) — `pass`
/// = `continue`. Vrai si une boucle enrobée → classe à déclarer.
pub fn wrap_loops(ss: &mut Vec<Json>) -> bool {
    let mut used = false;
    for s in ss.iter_mut() {
        if let Json::Obj(fs) = s {
            for x in fs.values_mut() {
                if let Json::Arr(a) = x {
                    used |= wrap_loops(a);
                }
            }
        }
        let t = tag(s);
        if t != "For" && t != "While" {
            continue;
        }
        if matches!(get(s, "tg"), Some(tg)
            if matches!(get(tg, "id"), Some(Json::Str(n)) if n == "_swo"))
        {
            continue; // boucle factice du switch — pas une cible
        }
        let Json::Arr(bs) = get(s, "body").cloned().unwrap_or(Json::Arr(vec![]))
            else { continue };
        if !has_jcnt(&Json::Arr(bs.clone())) {
            continue;
        }
        let Json::Obj(fs) = s else { continue };
        fs.insert("body".into(), Json::Arr(vec![tryp(bs, name("_Lc_JCnt"))]));
        used = true;
    }
    used
}
