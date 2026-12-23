//! "Did you mean" suggestions — Levenshtein over known names.
//!
//! Attached to `EvalError::hint` at sites that know the candidate
//! set (env bindings, builtins, methods, kwargs).

/// Damerau-Levenshtein (OSA): edit distance where a letter swap
/// counts 1 — the most common typo (`pritn` → `print` = 1).
fn lev(a: &str, b: &str) -> usize {
    let (a, b): (Vec<char>, Vec<char>) = (a.chars().collect(), b.chars().collect());
    let mut prev2: Vec<usize> = Vec::new();
    let mut prev: Vec<usize> = (0..=b.len()).collect();
    for (i, ca) in a.iter().enumerate() {
        let mut cur = vec![i + 1; b.len() + 1];
        for (j, cb) in b.iter().enumerate() {
            cur[j + 1] = (prev[j] + usize::from(ca != cb))
                .min(prev[j + 1] + 1)
                .min(cur[j] + 1);
            // Adjacent transposition: `ab` → `ba` in one edit.
            if i > 0 && j > 0 && *ca == b[j - 1] && a[i - 1] == *cb {
                cur[j + 1] = cur[j + 1].min(prev2[j - 1] + 1);
            }
        }
        prev2 = prev;
        prev = cur;
    }
    prev[b.len()]
}

/// Closest candidate to `name`, or `None` when nothing is near
/// enough. Threshold: at most 1/3 of the name length, min 1,
/// capped at 3 — `pritn`→`print` (1), `foo`→`fibonacci` (no).
pub fn closest<'a, I>(name: &str, candidates: I) -> Option<String>
where
    I: IntoIterator<Item = &'a str>,
{
    let max = (name.len() / 3).clamp(1, 3);
    let mut best: Option<(&str, usize)> = None;
    for c in candidates {
        if c.is_empty() {
            continue;
        }
        let d = lev(name, c);
        if d <= max && best.map_or(true, |(_, bd)| d < bd) {
            best = Some((c, d));
        }
    }
    best.map(|(c, _)| c.to_string())
}

/// Localized suggestion text for `EvalError::hint`.
pub fn did_you_mean(name: &str) -> String {
    juv_rt::terr!("did you mean '{name}'?", "vouliez-vous dire '{name}' ?")
}

/// One-liner for error sites: attach a did-you-mean hint when a
/// candidate is close enough, else return the error untouched.
pub fn hint(e: crate::EvalError, name: &str, cands: Vec<String>) -> crate::EvalError {
    match closest(name, cands.iter().map(String::as_str)) {
        Some(c) => e.with_hint(did_you_mean(&c)),
        None => e,
    }
}

/// The visible namespace at a call site: scope bindings (all
/// parents) + pre-linked fns/builtins — the suggestion pool.
pub fn candidates(ctx: &crate::eval_expr::Ctx, env: &crate::Env) -> Vec<String> {
    let mut v = env.names();
    v.extend(ctx.resolve.keys().cloned());
    v
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn close_names() {
        assert_eq!(closest("pritn", ["print", "println"]), Some("print".into()));
        assert_eq!(closest("lenght", ["len", "length", "lit"]), Some("length".into()));
        assert_eq!(closest("zzz_unknown", ["print", "len"]), None);
        assert_eq!(closest("ab", ["abc", "xyz"]), Some("abc".into()));
    }
}
