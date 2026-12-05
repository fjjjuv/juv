//! Traces persistées dans le GSP (M4) : records `TRC|fn|sig` —
//! le graphe transporte la mémoire des observations.

use juv_gsp::{lower_module, persist, Graph};
use juv_syntax::parse_source;

fn gsp(src: &str) -> Graph {
    let m = parse_source(src).unwrap();
    let mut g = Graph::new();
    lower_module(&mut g, &m);
    g
}

#[test]
fn traces_roundtrip() {
    let mut g = gsp("def f(x): return x + 1");
    g.traces
        .entry("f".into())
        .or_default()
        .insert("int".into());
    g.traces.entry("g".into()).or_default().extend([
        "int".into(),
        "str".into(),
    ]);
    let txt = persist::to_string(&g);
    assert!(txt.contains("TRC|f|int"));
    assert!(txt.contains("TRC|g|str"));
    let g2 = persist::load(&mut std::io::Cursor::new(txt)).unwrap();
    assert_eq!(g2.traces, g.traces);
    // le graphe est intact
    assert_eq!(g2.len(), g.len());
}

#[test]
fn no_traces_no_records() {
    let g = gsp("x = 1");
    let txt = persist::to_string(&g);
    assert!(!txt.contains("TRC"));
    let g2 = persist::load(&mut std::io::Cursor::new(txt)).unwrap();
    assert!(g2.traces.is_empty());
}
