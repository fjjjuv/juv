## What & why

<!-- Describe the change and the motivation — link the issue. -->

Closes #

## Checklist

- [ ] `cargo build` + `cargo test --workspace` green
- [ ] `juv test tests/golden` — 17/17
- [ ] New feature → unit test + golden e2e + TRACKING.md line
      (JOURNAL.md — local only, not versioned)
- [ ] Source files ≤ ~150 lines
- [ ] Zero new external dependencies
- [ ] Docs updated (EN canonical + `_FR` mirror)
- [ ] Error messages via `lang::t("fr", "en")` — English default
