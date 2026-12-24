//! M1.8 tests — suite : any/all, round-trip persistance lambda.

use juv_eval::Session;

fn eval_str(src: &str) -> String {
    // i18n'd messages — pin English regardless of user config.
    std::env::set_var("JUV_LANG", "en");
    let mut s = Session::new();
    s.eval_source(&format!("result = {src}\n")).unwrap();
    s.eval_source("result\n").unwrap().unwrap_or_else(|| "none".into())
}
#[test]
fn any_all() {
    assert_eq!(eval_str("any([0, 0, 3])"), "true");
    assert_eq!(eval_str("any([])"), "false");
    assert_eq!(eval_str("all([1, 2, 0])"), "false");
    assert_eq!(eval_str("all([1, \"a\"])"), "true");
}

// ---- Round-trip persistance lambda ----

#[test]
fn persist_roundtrip_lambda() {
    let src = "f = lambda x, y: x * y\na = b = f(2, 3)\n";
    let m = juv_syntax::parse_source(src).unwrap();
    let mut g = juv_gsp::Graph::new();
    juv_gsp::lower_module(&mut g, &m);
    let txt = juv_gsp::persist::to_string(&g);
    let mut cursor = std::io::Cursor::new(txt.as_bytes());
    let g2 = juv_gsp::persist::load(&mut cursor).unwrap();
    assert_eq!(juv_gsp::persist::to_string(&g2), txt);
}
