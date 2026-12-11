//! Types Rust effacés : `skip_ty` (`&T` `*` `<…>` `[T;n]`
//! `(A,B)` `A::B` `dyn`/`impl`/`fn`, bornes `+`/`'a`), `skip_gen`
//! (`<…>` équilibré, `>>`=deux `>`).

use super::jsl::T;
use super::rc::P;

/// A Rust type — consumes a form, then `+`/`&`/`*`/bound
/// `dyn`/`impl` chained (bounds) else stops.
pub fn skip_ty(p: &mut P) -> Result<(), String> {
    loop {
        ty_atom(p)?;
        p.nl();
        if p.at_op("+") || p.at_op("&") || p.at_op("*") || p.at_op("&&")
            || p.kw("dyn") || p.kw("impl")
        {
            continue;
        }
        return Ok(());
    }
}

/// Atome de type : `&` `*` `mut` `const`, `<…>`, `[…]`, `(…)`,
/// ident (+`::`path +`<…>` +`!`-macro), lifetime.
fn ty_atom(p: &mut P) -> Result<(), String> {
    p.nl();
    match p.peek().clone() {
        T::Op("&") | T::Op("*") | T::Op("&&") => {
            p.i += 1;
            ty_atom(p)
        }
        T::Op("<") => skip_gen(p),
        T::P(c) if c == b'[' || c == b'(' => {
            let _ = p.skip_bal(c);
            Ok(())
        }
        T::Id(n) => {
            p.i += 1;
            if n.starts_with('\'')
                || matches!(n.as_str(), "mut" | "const" | "ref" | "dyn"
                    | "impl" | "unsafe" | "extern" | "fn")
            {
                return Ok(()); // lifetime / qualifieur
            }
            loop {
                if p.at_op("::") {
                    p.i += 1;
                    p.nl();
                    if p.at_op("<") {
                        skip_gen(p)?;
                    }
                    if matches!(p.peek(), T::Id(_)) {
                        p.i += 1;
                    } else {
                        return Ok(());
                    }
                } else if p.at_op("<") {
                    skip_gen(p)?;
                } else {
                    return Ok(());
                }
            }
        }
        t => Err(juv_rt::terr!("type expected, got {t:?}", "type attendu, vu {t:?}")),
    }
}

/// `<…>` équilibré (`>>` = deux `>`).
pub(super) fn skip_gen(p: &mut P) -> Result<(), String> {
    let mut d = 0usize;
    loop {
        match p.bump() {
            T::Op("<") => d += 1,
            T::Op(">") => {
                d -= 1;
                if d == 0 {
                    return Ok(());
                }
            }
            T::Op(">>") => {
                d = d.saturating_sub(2);
                if d == 0 {
                    return Ok(());
                }
            }
            T::Eof => return Err(juv_rt::terr!("generics `<…>` unclosed", "génériques `<…>` non fermés")),
            _ => {}
        }
    }
}


/// Struct fields: `[pub] name : T ,` repeated until `}`.
pub(super) fn fields(p: &mut P) -> Result<Vec<String>, String> {
    let mut fs = vec![];
    while !p.at_p(b'}') {
        p.semi();
        p.attrs();
        if p.kw("pub") {
            super::rcd2::pub_qual(p)?;
        }
        p.nl();
        if p.at_p(b'}') {
            break;
        }
        let T::Id(f) = p.bump() else {
            return Err(juv_rt::terr!("struct field expected", "champ de struct attendu"));
        };
        p.op(":")?;
        skip_ty(p)?;
        fs.push(f);
        p.nl();
        if p.at_op(",") {
            p.i += 1;
        }
    }
    Ok(fs)
}
