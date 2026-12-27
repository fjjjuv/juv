//! match patterns — composite shapes (list/dict destructuring).

use super::*;

/// `[p, q]`, `[p, *rest, q]`, `{k: p}` — recursive destructuring;
/// anything else is literal equality. Captures land in `scope`.
pub(crate) fn match_composite(
    ctx: &Ctx,
    scope: &Env,
    pat: NodeId,
    v: &Value,
    line: u32,
) -> Result<bool, EvalError> {
    match ctx.g.kind(pat) {
        // exact `[p, q]` or `[p, *rest, q]` — a `Spread` in the
        // list pattern captures the middle slice (Python `*x`).
        NodeKind::List(pats) => {
            let Value::List(items) = v else {
                return Ok(false);
            };
            let items = items.lock().unwrap().clone();
            let star = pats
                .iter()
                .position(|p| matches!(ctx.g.kind(*p), NodeKind::Spread(_)));
            match star {
                None => {
                    if items.len() != pats.len() {
                        return Ok(false);
                    }
                    for (p, item) in pats.iter().zip(items) {
                        if !match_pattern(ctx, scope, *p, &item, line)? {
                            return Ok(false);
                        }
                    }
                }
                Some(st) => {
                    let tail = pats.len() - st - 1;
                    if items.len() < st + tail {
                        return Ok(false);
                    }
                    for (p, item) in pats[..st].iter().zip(&items[..st]) {
                        if !match_pattern(ctx, scope, *p, item, line)? {
                            return Ok(false);
                        }
                    }
                    for (p, item) in pats[st + 1..]
                        .iter()
                        .zip(&items[items.len() - tail..])
                    {
                        if !match_pattern(ctx, scope, *p, item, line)? {
                            return Ok(false);
                        }
                    }
                    let NodeKind::Spread(sp) = ctx.g.kind(pats[st]) else {
                        unreachable!()
                    };
                    let mid = items[st..items.len() - tail].to_vec();
                    if !match_pattern(ctx, scope, *sp, &Value::list(mid), line)? {
                        return Ok(false);
                    }
                }
            }
            Ok(true)
        }
        // `{k: p, ..}` — exact dict on present keys: each
        // evaluated key must exist in the subject dict and its value
        // match the sub-pattern (X1 MatchMapping).
        NodeKind::Dict(pairs) => {
            let Value::Dict(m) = v else {
                return Ok(false);
            };
            let m = m.lock().unwrap().clone();
            for (k, pv) in pairs {
                let kv = eval_expr(ctx, scope, *k)?;
                let rk = juv_rt::RtKey::of(&kv)
                    .map_err(|e| EvalError::new(format!("{e}"), line))?;
                let Some(item) = m.get(&rk) else {
                    return Ok(false);
                };
                if !match_pattern(ctx, scope, *pv, item, line)? {
                    return Ok(false);
                }
            }
            Ok(true)
        }
        // Literal / any expr: equality with the evaluated value
        _ => Ok(eval_expr(ctx, scope, pat)? == *v),
    }
}
