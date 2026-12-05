//! JUVG2 binaire : round-trip graphe + traces — l'oracle est le format
//! texte JUVG1 (`to_string` couvre déjà tous les kinds : même sortie
//! texte après passage par le binaire = tous les champs préservés).

use juv_gsp::{lower_module, persist, Graph};
use juv_syntax::parse_source;

fn gsp(src: &str) -> Graph {
    let m = parse_source(src).unwrap();
    let mut g = Graph::new();
    lower_module(&mut g, &m);
    g
}

fn roundtrip(src: &str) {
    let g = gsp(src);
    let bytes = persist::to_bytes(&g);
    let g2 = persist::load_bin(&mut &bytes[..]).unwrap();
    assert_eq!(persist::to_string(&g2), persist::to_string(&g));
}

#[test]
fn bin_roundtrip_full_lang() {
    roundtrip(
        "def f(a, b=2, *rest, **kw):\n    return a + b\n\
         class P:\n    def init(self, x):\n        self.x = x\n\
         mut l = [1, 2, 3]\nfor i in l:\n    l[i] = i * 2\n\
         d = {\"k\": l[0], \"j\": {4, 5}}\n\
         match l[0]:\n    case 0:\n        pass\n    case _:\n        raise P(9)\n\
         try:\n    l[10]\nexcept P as e:\n    pass\nfinally:\n    pass\n\
         with P(1) as p:\n    pass\n\
         g = lambda x: x * 2\nq = [x * 2 for x in l if x > 1]\n\
         s = f\"{l[0]} et {d[\\\"k\\\"]}\"\nx = a if true else b\n\
         foreign \"t.dll\": nat(a, b) -> int\nforeign \"t.dll\": g() -> str\n\
         def ctr(x):\n    requires: x > 0\n    ensures: result >= 0\n    state:\n        n = 0\n    n = n + x\n    return n\n",
    );
}

#[test]
fn bin_roundtrip_traces() {
    let mut g = gsp("def f(x): return x");
    g.traces.entry("f".into()).or_default().insert("int".into());
    let bytes = persist::to_bytes(&g);
    let g2 = persist::load_bin(&mut &bytes[..]).unwrap();
    assert_eq!(g2.traces, g.traces);
}

#[test]
fn bin_rejects_juvg1_and_garbage() {
    assert!(persist::load_bin(&mut &b"JUVG1\n0|1|INT|2"[..]).is_err());
    assert!(persist::load_bin(&mut &b"JUVG2\x99garbage"[..]).is_err());
    assert!(persist::load_bin(&mut &b""[..]).is_err());
}
