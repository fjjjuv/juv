//! Tail of `pypexpr2/4`: f-strings → FStr/FV, `def`/`lambda`
//! params — pyast quirks replicated: posonly (before `/`)
//! and kwonly (after a bare `*`) excluded from `args`, `:`/`->`
//! annotations consumed then ignored.

use super::pyp::{a, o, s, P};
use super::pytok::FPt;
use juv_eval::json_parse::Json;

/// f-string: `FPt::L` → Const str, `FPt::X` → FV (sub-tokens
/// re-parsed by a throwaway `P`). `p` only serves `err`.
pub fn fstr(p: &mut P, parts: &[FPt]) -> Result<Json, String> {
    let mut vals = Vec::new();
    for pt in parts {
        match pt {
            FPt::L(t) => vals.push(o(&[
                ("t", s("Const")),
                ("v", Json::Str(t.clone())),
            ])),
            FPt::X(ts) => {
                let mut q = P { t: ts.clone(), i: 0 };
                let e = q.expr()?;
                vals.push(o(&[("t", s("FV")), ("v", e)]));
            }
        }
    }
    let _ = p;
    Ok(o(&[("t", s("FStr")), ("vals", a(vals))]))
}

/// `def f(…)` / `lambda …` : args, defaults, `*a`, `**k`.
/// Returns (args, defs, star, kw, posonly_count) — posonly
/// (before `/`) and kwonly (after a bare `*`) don't appear in
/// `args`, faithful to pyast script's `n.args.args`.
pub fn params(
    p: &mut P,
    parens: bool,
) -> Result<(Vec<String>, Vec<Json>, Json, Json, usize), String> {
    if parens {
        p.need_op("(")?;
    }
    let (mut args, mut defs) = (Vec::new(), Vec::new());
    let (mut star, mut kw) = (super::pyp::n(), super::pyp::n());
    let (mut posonly, mut kwonly) = (0usize, false);
    loop {
        if p.is_op(")") || p.at_eol() || p.is_op(":") {
            break;
        }
        if p.eat_op("/") {
            posonly = args.len();
        } else if p.eat_op("*") {
            if p.is_op(",") || p.is_op(")") || p.is_op(":") {
                kwonly = true; // `*` nu → suite kwonly droppée
            } else {
                let w = p.ident()?;
                if parens {
                    annot(p)?;
                }
                star = s(&w);
            }
        } else if p.eat_op("**") {
            let w = p.ident()?;
            if parens {
                annot(p)?;
            }
            kw = s(&w);
        } else {
            let w = p.ident()?;
            if parens {
                annot(p)?;
            }
            if kwonly {
                if p.eat_op("=") {
                    super::pypexpr::expr(p)?; // kw default jeté
                }
            } else {
                args.push(w);
                if p.eat_op("=") {
                    defs.push(super::pypexpr::expr(p)?);
                }
            }
        }
        if !p.eat_op(",") {
            break;
        }
    }
    if parens {
        p.need_op(")")?;
    }
    args.drain(..posonly.min(args.len()));
    Ok((args, defs, star, kw, posonly))
}

/// optional `: annotation` — consumed then ignored (pyast same).
fn annot(p: &mut P) -> Result<(), String> {
    if p.eat_op(":") {
        let mut d = 0usize;
        while !p.at_eol() {
            match p.at() {
                super::pytok::T::Op("(" | "[" | "{") => d += 1,
                super::pytok::T::Op(")" | "]" | "}") => {
                    if d == 0 {
                        break;
                    }
                    d -= 1;
                }
                super::pytok::T::Op(",") if d == 0 => break,
                _ => {}
            }
            if d == 0
                && matches!(p.at(), super::pytok::T::Op("=" | ")"))
            {
                break;
            }
            p.i += 1;
        }
    }
    Ok(())
}
