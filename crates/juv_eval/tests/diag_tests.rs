//! Diagnostics (issue #2 — D1): errors carry file:line:col +
//! "did you mean" hints; identical statements keep distinct
//! positions (no stmt dedup); file attribution via g.files.

use juv_eval::{run_module, EvalError};
use juv_gsp::{lower_module, lower_module_at, Graph};
use juv_syntax::parse_source;

fn err(src: &str) -> EvalError {
    // i18n'd messages — pin English regardless of user config.
    std::env::set_var("JUV_LANG", "en");
    let m = parse_source(src).unwrap();
    let mut g = Graph::new();
    let root = lower_module(&mut g, &m);
    run_module(&g, root).unwrap_err()
}

#[test]
fn unknown_name_has_position_and_hint() {
    let e = err("x = 1\npritn(x)\n");
    assert_eq!(e.line, 2);
    assert!(e.col > 0, "col must be set: {e:?}");
    let h = e.hint.expect("missing did-you-mean hint");
    assert!(h.contains("print"), "hint should suggest print: {h}");
}

#[test]
fn error_line_points_to_failing_stmt() {
    let e = err("x = 1\ny = 2\nz = undefined_name + 1\n");
    assert_eq!(e.line, 3, "expected line 3, got {e:?}");
}

#[test]
fn identical_stmts_keep_distinct_positions() {
    // Regression: stmt intern must NOT dedup — two `pass` nodes
    // at different lines need separate NodeIds or an error on
    // the 2nd would report the 1st's position.
    let m = parse_source("pass\npass\npass\n").unwrap();
    let mut g = Graph::new();
    lower_module(&mut g, &m);
    let passes = (0..g.len() as u32)
        .filter(|&i| matches!(g.kind(i), juv_gsp::NodeKind::Pass))
        .count();
    assert_eq!(passes, 3, "each pass must be a distinct node");
}

#[test]
fn file_attribution_via_files_table() {
    let m = parse_source("pritn(1)\n").unwrap();
    let mut g = Graph::new();
    let fid = g.file_idx("lib_helper.juv");
    let root = lower_module_at(&mut g, &m, fid);
    let e = run_module(&g, root).unwrap_err();
    assert_eq!(g.file_of(e.file), "lib_helper.juv");
}

#[test]
fn index_error_keeps_position() {
    let e = err("l = [1, 2]\nprint(l[9])\n");
    assert_eq!(e.line, 2);
    assert!(e.col > 0);
}
