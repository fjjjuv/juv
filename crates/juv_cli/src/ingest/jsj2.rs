//! JS cursor, part 2 (`jsj::P`): line continuations,
//! statement boundaries (simplified ASI) and tail
//! d'affectation `x = e`/`x op= e`/`x++`.

use super::jsj::{assign, aug, bin, call, cmp, jadd2, jn, js, name, obj, P};
use super::jsl::T;
use juv_eval::json_parse::Json;

pub use super::jsj3::{boundary, semi, skip_line};

impl P {
    /// Nl before an operator that can't start an
    /// expression → skip it (explicit line continuation).
    pub fn nl_before_cont(&mut self) {
        if matches!(self.peek(), T::Nl) {
            match self.at(1) {
                T::Op("?") | T::Op(":") | T::Op(".") | T::Op("=>") | T::Op(",")
                | T::Op("&&") | T::Op("||") | T::Op("??") => self.nl(),
                _ => {}
            }
        }
    }
    /// `x = e`/`x op= e`/`x++`/`x--` at stmt head — `None` =
    /// ExprStmt. `o.k` (`jget`) → `jset(o,k,v)` ; `?.` → refus.
    pub fn tail_of(&mut self, tg: Json) -> Result<Option<Json>, String> {
        let set = unget2(&tg);
        let sub = super::jse3::unget(tg.clone());
// Target `o.k`: read via `tg` (`jget` — missing key →
        // none, required by `||=`/`??=`); write `jset(o,k,v)` —
        // dict insert / list index+extension / object field or
        // setter `set_k` (builtin eval-side `jsprop.rs`).
        let fin = |dstmt: Json, v: Json| -> Json {
            match &set {
                Some((o, k)) => obj("ExprStmt", &[("v",
                    call(name("jset"), vec![o.clone(), k.clone(), v]))]),
                None => dstmt,
            }
        };
        if super::pyexpr::tag(&tg) == "IfExp"
            && ["=", "+=", "-=", "*=", "/=", "%=", "**=", "&=", "|=",
                "^=", "<<=", ">>=", ">>>=", "||=", "&&=", "??=",
                "++", "--"]
                .iter()
                .any(|o| self.at_op(o))
        {
            return Err(juv_rt::terr!("assignment to `?.` not allowed (as in JS)", "assignation sur `?.` impossible (comme en JS)"));
        }
        let st = if self.at_op("=") {
            self.i += 1;
            let v = super::jse::expr(self)?;
            Some(fin(assign(sub.clone(), v.clone()), v))
        } else if let Some(py) = [
            ("+=", "Add"), ("-=", "Sub"), ("*=", "Mult"), ("/=", "Div"),
            ("%=", "Mod"), ("**=", "Pow"), ("&=", "BitAnd"), ("|=", "BitOr"),
            ("^=", "BitXor"), ("<<=", "LShift"), (">>=", "RShift"),
            (">>>=", "URShift"),
        ]
        .iter()
        .find(|(o, _)| self.at_op(o))
        .map(|(_, py)| *py)
        {
            self.i += 1;
            let v = super::jse::expr(self)?;
            { let (w, r) = opset(&sub, tg, py, v); Some(fin(w, r)) }
        } else if self.at_op("||=") || self.at_op("&&=") {
            // `x ||= e`/`x &&= e` → `x = x or/and e` (native laziness).
            let py = if self.at_op("||=") { "Or" } else { "And" };
            self.i += 1;
            let v = super::jse::expr(self)?;
            let b = |r: Json| obj("BoolOp", &[("op", js(py)),
                ("vals", Json::Arr(vec![r, v.clone()]))]);
            Some(fin(assign(sub.clone(), b(sub.clone())), b(tg)))
        } else if self.at_op("??=") {
            // `x ??= e` → `x = (x if x is not none else e)`.
            self.i += 1;
            let v = super::jse::expr(self)?;
            let n = obj("Const", &[("v", Json::Null)]);
            let i = |r: Json| obj("IfExp", &[("test",
                cmp(r.clone(), "IsNot", n.clone())), ("b", r),
                ("o", v.clone())]);
            Some(fin(assign(sub.clone(), i(sub.clone())), i(tg)))
        } else if self.at_op("++") || self.at_op("--") {
            let py = if self.at_op("++") { "Add" } else { "Sub" };
            self.i += 1;
            let u = obj("Const", &[("v", jn(1.0))]);
            { let (w, r) = opset(&sub, tg, py, u); Some(fin(w, r)) }
        } else {
            None
        };
        Ok(st)
    }
}

/// `(stmt, value)` for `tg op= v`/`tg++` — JS `Add` → `jadd`
/// (concat/coerce), autres ops → `Aug`/`bin` natifs.
fn opset(sub: &Json, tg: Json, py: &str, v: Json) -> (Json, Json) {
    if py == "Add" {
        (assign(sub.clone(), jadd2(sub.clone(), v.clone())),
         jadd2(tg, v))
    } else {
        (aug(sub.clone(), py, v.clone()), bin(tg, py, v))
    }
}

/// `jget(o,"k")` → `Some((o,k))` — cible d'assign gardée.
fn unget2(t: &Json) -> Option<(Json, Json)> {
    let f = super::pyexpr::get(t, "f").cloned().unwrap_or(Json::Null);
    if super::pyexpr::tag(t) != "Call"
        || super::pyexpr::tag(&f) != "Name"
        || super::pyexpr::s(&f, "id") != "jget"
    {
        return None;
    }
    let a = super::pyexpr::arr(t, "a");
    let g = |i: usize| a.get(i).cloned().unwrap_or(Json::Null);
    Some((g(0), g(1)))
}

// `skip_line`/`semi`/`boundary` : `jsj3.rs` (réexportés ci-dessus).
