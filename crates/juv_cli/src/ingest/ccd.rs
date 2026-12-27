//! C 선언부 — `decl`: 타입 단어 소비 → declarator 나열.
//! `T f(…) {B}` → `Fn`, 프로토타입(`;`) → 무시, `int a[n]` →
//! `[0] * n`, `T x = e`/`{…}` 초기화 → `Assign`. `struct N {…}`
//! 정의는 `p.structs`에 수집하고 위치 초기화는 `Dict`가 된다.
//! `;`는 소비하지 않는다 (호출자/for-init이 처리).

use super::cc::P;
use super::jsj::{assign, bin, name, obj};
use super::jsl::T;
use juv_eval::json_parse::Json;

/// 선언부를 시작하는 타입/수식어 단어 (`struct`/`enum` 제외 —
/// 그쪽은 별도 처리).
pub(super) fn type_word(w: &str) -> bool {
    const TY: &[&str] = &[
        "void", "char", "short", "int", "long", "float", "double",
        "bool", "_Bool", "signed", "unsigned", "const", "static",
        "volatile", "register", "extern", "auto", "inline", "size_t",
    ];
    TY.contains(&w)
}

/// 타입 시퀀스 소비. `struct N`이면 `Some(N)` 반환; `struct N {…}`는
/// 필드를 `p.structs`에 기록.
pub(super) fn skip_type(p: &mut P) -> Result<Option<String>, String> {
    let mut st: Option<String> = None;
    loop {
        p.nl();
        let w = if let T::Id(w) = p.peek() { w.clone() } else { break };
        if w == "struct" || w == "union" || w == "enum" {
            p.i += 1;
            p.nl();
            if let T::Id(n) = p.peek() {
                if w == "struct" {
                    st = Some(n.clone());
                }
                p.i += 1;
            }
            p.nl();
            if p.at_p(b'{') {
                p.i += 1;
                let fs = super::ccd2::struct_fields(p)?;
                if let (true, Some(n)) = (w == "struct", st.clone()) {
                    p.structs.insert(n, fs);
                }
            }
        } else if type_word(&w) {
            p.i += 1;
        } else {
            break;
        }
    }
    Ok(st)
}

/// `decl` 진입점 — stmt에서 `at_type()` 이후 호출.
pub fn decl(p: &mut P) -> Result<Vec<Json>, String> {
    let st = skip_type(p)?;
    let mut out = vec![];
    loop {
        p.nl();
        while p.at_op("*") {
            p.i += 1;
        }
        let n = if let T::Id(n) = p.peek() { n.clone() } else {
            return Ok(out); // `struct N {…} ;` 같은 정의-only
        };
        p.i += 1;
        p.nl();
        if p.at_p(b'(') {
            return super::ccd2::func_rest(p, &n, out);
        }
        // 변수 declarator: 차원 `[n]`(최대 1) + 선택 초기화.
        let mut dim: Option<Json> = None;
        while p.at_p(b'[') {
            p.i += 1;
            if dim.is_some() {
                return Err(juv_rt::terr!("multi-dimensional arrays not supported (v0)", "tableaux multi-dim non supportés (v0)"));
            }
            dim = if p.at_p(b']') { None } else { Some(super::cce::expr(p)?) };
            p.p(b']')?;
            p.nl();
        }
        let v = if p.at_op("=") {
            p.i += 1;
            p.nl();
            initializer(p, st.as_deref(), dim.is_some())?
        } else if let Some(d) = dim {
            bin(obj("List", &[("elts", Json::Arr(vec![super::clx::jnc(0.0)]))]),
                "Mult", d)
        } else if st.is_some() {
            // `struct N v;` 무초기화 → 빈 Dict (jset 대상).
            obj("Dict", &[("ks", Json::Arr(vec![])), ("vs", Json::Arr(vec![]))])
        } else {
            super::clx::jnc(0.0)
        };
        out.push(assign(name(&n), v));
        p.nl();
        if p.at_op(",") {
            p.i += 1;
        } else {
            return Ok(out);
        }
    }
}

/// `= expr` 또는 `= { e, … }`. struct 알려짐 + 위치 초기화 → Dict.
fn initializer(
    p: &mut P,
    st: Option<&str>,
    is_array: bool,
) -> Result<Json, String> {
    if !p.at_p(b'{') {
        return super::cce::expr(p);
    }
    p.i += 1;
    let mut vs = vec![];
    while !p.at_p(b'}') {
        vs.push(super::cce::expr(p)?);
        p.nl();
        if p.at_op(",") {
            p.i += 1;
            p.nl();
        } else {
            break;
        }
    }
    p.p(b'}')?;
    if !is_array {
        if let Some(fs) = st.and_then(|n| p.structs.get(n)) {
            let ks = fs.iter().take(vs.len())
                .map(|f| super::cce2::cstr(f)).collect();
            return Ok(obj("Dict", &[("ks", Json::Arr(ks)),
                ("vs", Json::Arr(vs))]));
        }
    }
    Ok(obj("List", &[("elts", Json::Arr(vs))]))
}
