//! Patterns Elixir — `clauses` (`pat [when g] -> stmts`),
//! `pat_chain`/`pat_chain_expr` (`case`→If/IfExp), `merge_clauses`
//! (multi-clause `def`→`Fn`+internal `if`), `tailify` (return
//! implicite), `destructure` (`{a,b}`/`[h|t]`=v), `fn_`→Lambda.

use super::elp::P;
use juv_eval::json_parse::Json;

pub use super::elps3b::pat_parts_pub;

/// `pat [when g] -> stmts` clauses until `end` (consumed).
/// `cond`: `pat` = condition-expr (no pattern).
pub fn clauses(
    p: &mut P,
) -> Result<Vec<(Json, Option<Json>, Vec<Json>)>, String> {
    p.nl();
    if p.kw("do") {
        p.i += 1;
    }
    let mut cs = vec![];
    loop {
        p.semi();
        if p.kw("end") {
            p.i += 1;
            break;
        }
        let pat = super::elpe::expr(p, 0)?;
        let g = if p.kw("when") {
            p.i += 1;
            Some(super::elpe::expr(p, 0)?)
        } else {
            None
        };
        p.nl();
        p.op("->")?;
        let mut body = vec![];
        loop {
            p.semi();
            if p.at_end() {
                break;
            }
            // Clause suivante ? `expr ->` en lookahead (un stmt
            // body never ends with `->`).
            let save = p.i;
            if super::elpe::expr(p, 0).is_ok() && p.at_op("->") {
                p.i = save;
                break;
            }
            p.i = save;
            body.extend(super::elpb::stmt(p)?);
            p.semi();
            if p.at_end() {
                break;
            }
        }
        cs.push((pat, g, body));
        p.semi();
    }
    Ok(cs)
}



// `pat_chain`/`pat_chain_expr` : `elps9.rs`.

