//! `export …` — extrait de `jspi` : `export <decl>` émet la
//! déclaration ; `export default e` → `default = e`.

use super::jsj::{obj, P};
use juv_eval::json_parse::Json;

/// `export …` — `export <decl>` emits the declaration (top-level
/// importable) ; `export default e` → `default = e`.
pub fn export_(p: &mut P) -> Result<Vec<Json>, String> {
    p.i += 1; // `export`
    p.nl();
    let dflt = p.kw("default");
    if dflt { p.i += 1; }
    if ["function", "class", "async", "let", "const", "var"]
        .iter().any(|k| p.kw(k))
    {
        let mut v = super::jsp::stmt(p)?;
        p.exports.extend(super::jsex::decl_names(&v));
        if dflt {
            // `export default function f` → `default = f`.
            let nm = super::pyexpr::s(&v[0], "name").to_string();
            if !nm.is_empty() {
                v.push(super::jsj::assign(
                    super::jsj::name("default"),
                    super::jsj::name(&nm),
                ));
            }
            p.exports.push("default".into());
        }
        return Ok(v);
    }
    if dflt {
        p.exports.push("default".into());
        return Ok(vec![super::jsj::assign(
            super::jsj::name("default"), super::jse::expr(p)?)]);
    }
    // `export * [as ns] from 'm'` → jsex::star (by name).
    if p.at_op("*") { return super::jsex::star(p); }
    // `export {a,b as c} from 'm'` → jimp ; local → `dst = src`
    // (alias bound for `_im.dst`).
    if p.at_p(b'{') {
        let names = super::jspi::names_brace(p)?;
        p.exports.extend(names.iter().map(|(_, d)| d.clone()));
        if p.kw("from") {
            p.im.push("_im".into());
            return Ok(vec![super::jspi::jimp(&super::jspi::from(p)?, "_im", names)]);
        }
        return Ok(names.iter().filter(|(s, d)| s != d)
            .map(|(s, d)| super::jsj::assign(
                super::jsj::name(d), super::jsj::name(s)))
            .collect());
    }
    super::jsj2::skip_line(p);
    Ok(vec![obj("Import", &[])])
}
