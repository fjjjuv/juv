//! Diagnostics renderer (issue #2 — D1): `file:line:col` +
//! source excerpt + caret + optional "did you mean" hint.
//!
//! ```text
//! erreur: main.juv:12:7: nom inconnu 'pritn'
//!    12 | pritn("hello")
//!       |       ^
//!       = vouliez-vous dire 'print' ?
//! ```

/// Renders a diagnostic on stderr. `file` = path shown to the
/// user; the source is re-read for the excerpt (error path =
/// cold). `col`/`line` are 1-based; `col == 0` = unknown column
/// (caret under the first non-blank char, which is where the
/// statement visually starts). `col == u32::MAX` = the lexer's
/// end-of-line sentinel (Newline token) — caret at line end.
pub fn report(file: &str, line: u32, col: u32, msg: &str, hint: Option<&str>) {
    let err_w = crate::lang::t("error", "erreur");
    if line == 0 {
        // No position at all — plain message.
        eprintln!("{err_w}: {msg}");
        print_hint(hint);
        return;
    }
    let loc = match col {
        0 | u32::MAX => format!("{line}"),
        c => format!("{line}:{c}"),
    };
    // `\\?\` = Windows canonical-path prefix: kept for fs reads,
    // hidden in the header.
    let shown_file = file.strip_prefix("\\\\?\\").unwrap_or(file);
    eprintln!("{err_w}: {shown_file}:{loc}: {msg}");
    if let Some(src) = read_line(file, line) {
        let gutter = format!("{line}").len();
        let pad = " ".repeat(gutter);
        let shown = src.trim_end();
        eprintln!("{pad} | {shown}");
        // Caret: at `col`, end of line (MAX sentinel), or under
        // the first non-blank char when the column is unknown.
        let caret_col = if col == u32::MAX {
            shown.len()
        } else if col > 0 {
            (col as usize).saturating_sub(1).min(shown.len())
        } else {
            shown.len() - shown.trim_start().len()
        };
        eprintln!("{pad} | {}^", " ".repeat(caret_col));
    }
    print_hint(hint);
}

/// EvalError path: resolves `e.file` via the graph's file table.
pub fn report_eval(e: &juv_eval::EvalError, files: &[String], fallback: &str) {
    let file = files
        .get(e.file as usize)
        .map(String::as_str)
        .filter(|f| !f.is_empty())
        .unwrap_or(fallback);
    report(file, e.line, e.col, &e.msg, e.hint.as_deref());
}

fn print_hint(hint: Option<&str>) {
    if let Some(h) = hint {
        eprintln!("       = {h}");
    }
}

/// Reads source line `n` (1-based) of `file` — None on any
/// failure (missing file, out of range): the header still shows
/// the position.
fn read_line(file: &str, n: u32) -> Option<String> {
    juv_eval::read_source(std::path::Path::new(file))
        .ok()?
        .lines()
        .nth((n - 1) as usize)
        .map(|l| l.replace('\t', "    ")) // caret under the visible char
}
