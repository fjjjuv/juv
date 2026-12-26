//! Minimal line diff for `juv test` failures (zero deps, LCS).

/// Lines prefixed `"  "` (common), `"- "` (expected only),
/// `"+ "` (actual only) — a readable unified-ish diff for
/// golden outputs (small, O(n·m) is fine).
pub fn diff(expected: &str, actual: &str) -> Vec<String> {
    let e: Vec<&str> = expected.lines().collect();
    let a: Vec<&str> = actual.lines().collect();
    let (n, m) = (e.len(), a.len());
    let mut dp = vec![vec![0u32; m + 1]; n + 1];
    for i in (0..n).rev() {
        for j in (0..m).rev() {
            dp[i][j] = if e[i] == a[j] {
                dp[i + 1][j + 1] + 1
            } else {
                dp[i + 1][j].max(dp[i][j + 1])
            };
        }
    }
    let mut out = Vec::new();
    let (mut i, mut j) = (0, 0);
    while i < n && j < m {
        if e[i] == a[j] {
            out.push(format!("  {}", e[i]));
            i += 1;
            j += 1;
        } else if dp[i + 1][j] >= dp[i][j + 1] {
            out.push(format!("- {}", e[i]));
            i += 1;
        } else {
            out.push(format!("+ {}", a[j]));
            j += 1;
        }
    }
    while i < n {
        out.push(format!("- {}", e[i]));
        i += 1;
    }
    while j < m {
        out.push(format!("+ {}", a[j]));
        j += 1;
    }
    out
}

#[cfg(test)]
mod tests {
    use super::diff;

    #[test]
    fn identical_is_all_context() {
        assert_eq!(diff("a\nb\n", "a\nb\n"), vec!["  a", "  b"]);
    }

    #[test]
    fn changed_line_marks_both() {
        assert_eq!(diff("a\nx\nc\n", "a\ny\nc\n"), vec!["  a", "- x", "+ y", "  c"]);
    }

    #[test]
    fn extra_lines_marked_plus() {
        assert_eq!(diff("a\n", "a\nnew\n"), vec!["  a", "+ new"]);
    }

    #[test]
    fn empty_actual_all_minus() {
        assert_eq!(diff("a\nb\n", ""), vec!["- a", "- b"]);
    }
}
